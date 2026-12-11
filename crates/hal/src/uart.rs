//! Asynchronous serial communication.
//!
//! The driver configures a USART for 8 data bits, no parity, one stop bit and
//! the normal (non-doubled) speed mode. All operations are blocking and expect
//! interrupts to be handled elsewhere: no interrupts are enabled by this
//! module, and received bytes are not buffered.
//!
//! The transmit and receive pins are owned by [`Uart`] for as long as it
//! exists. Dropping the value releases them.

use una_core::{Baud, Error, Result};

use crate::clock::CPU_HZ;
use crate::gpio::{Mode, Pin};
use crate::interrupts;
use crate::pac::device;

/// The register block layout shared by every USART instance.
type Regs = device::usart0::RegisterBlock;

/// The largest value that fits into the 12-bit `UBRR` register.
const UBRR_MAX: u32 = 0x0FFF;

/// Returns the register block of the selected USART instance.
fn base(id: u8) -> Option<*const Regs> {
    match id {
        0 => Some(device::USART0::ptr() as *const Regs),
        #[cfg(feature = "atmega2560")]
        1 => Some(device::USART1::ptr() as *const Regs),
        #[cfg(feature = "atmega2560")]
        2 => Some(device::USART2::ptr() as *const Regs),
        #[cfg(feature = "atmega2560")]
        3 => Some(device::USART3::ptr() as *const Regs),
        _ => None,
    }
}

/// Returns the `(tx, rx)` Arduino pin numbers of a USART instance.
#[cfg(feature = "atmega328p")]
fn pins_for(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        _ => None,
    }
}

/// Returns the `(tx, rx)` Arduino pin numbers of a USART instance.
#[cfg(feature = "atmega2560")]
fn pins_for(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        1 => Some((18, 19)),
        2 => Some((16, 17)),
        3 => Some((14, 15)),
        _ => None,
    }
}

/// Computes the `UBRR` divisor for a baud rate.
///
/// `U2X` is always zero, so the divisor is `CPU_HZ / (16 * baud) - 1`.
fn ubrr_value(baud: Baud) -> Result<u16> {
    let rate = baud.as_baud();
    let scaled = rate.checked_mul(16).ok_or(Error::InvalidBaud)?;
    let divisor = CPU_HZ.checked_div(scaled).ok_or(Error::InvalidBaud)?;
    let ubrr = divisor.checked_sub(1).ok_or(Error::InvalidBaud)?;

    if ubrr > UBRR_MAX {
        return Err(Error::InvalidBaud);
    }

    Ok(ubrr as u16)
}

/// A USART configured for 8N1 asynchronous communication.
pub struct Uart {
    regs: *const Regs,
    _pins: (Pin, Pin),
    baud: Baud,
}

impl Uart {
    /// Creates a USART instance.
    ///
    /// `pins` is `(tx, rx)`. Both pins must match the Arduino pin numbers of
    /// the selected USART: `(1, 0)` for USART0 on both MCUs, plus
    /// `(18, 19)`, `(16, 17)` and `(14, 15)` for USART1 to USART3 on the
    /// ATmega2560.
    ///
    /// The TX pin is configured as an output and the RX pin as an input.
    /// Nothing is transmitted by this function.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unknown USART id or a pin
    /// pair that does not match the id, [`Error::InvalidBaud`] when the baud
    /// rate cannot be represented, and any error reported while configuring
    /// the pins.
    pub fn new(id: u8, mut pins: (Pin, Pin), baud: Baud) -> Result<Self> {
        let regs = base(id).ok_or(Error::InvalidArgument)?;
        let (tx, rx) = pins_for(id).ok_or(Error::InvalidArgument)?;

        if pins.0.number() != tx || pins.1.number() != rx {
            return Err(Error::InvalidArgument);
        }

        let ubrr = ubrr_value(baud)?;

        pins.0.mode(Mode::Output)?;
        pins.1.mode(Mode::Input)?;

        let uart = Self {
            regs,
            _pins: pins,
            baud,
        };
        uart.init_hardware(ubrr);

        Ok(uart)
    }

    /// Changes the baud rate.
    ///
    /// The new divisor is written as one 16-bit value with interrupts masked.
    /// Do not call this while a frame is being transmitted or received: the
    /// hardware has no buffer that would preserve the frame.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidBaud`] when the rate cannot be generated. The
    /// previous baud rate stays active in that case.
    pub fn baud(&mut self, baud: Baud) -> Result<()> {
        let ubrr = ubrr_value(baud)?;
        let regs = self.regs();

        interrupts::free(|| {
            // SAFETY: `ubrr` was checked to fit into the 12-bit UBRR field,
            // so no reserved bits are set.
            regs.ubrr0().write(|w| unsafe { w.bits(ubrr) });
        });

        self.baud = baud;

        Ok(())
    }

    /// Returns the configured baud rate.
    pub fn get_baud(&self) -> Baud {
        self.baud
    }

    /// Returns `true` when a received byte is waiting in the data register.
    pub fn available(&self) -> bool {
        self.regs().ucsr0a().read().rxc0().bit_is_set()
    }

    /// Blocks until a byte has been received.
    ///
    /// Reading the data register also clears the receive flags. A byte that
    /// arrived with an error is discarded and the error is returned instead.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Overrun`], [`Error::Framing`] or [`Error::Parity`]
    /// when the corresponding hardware flag was set for the received frame.
    pub fn read(&mut self) -> Result<u8> {
        let regs = self.regs();

        loop {
            if regs.ucsr0a().read().rxc0().bit_is_set() {
                return Self::take_byte(regs);
            }
        }
    }

    /// Reads a byte if one is already available.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WouldBlock`] when no byte is waiting, and the same
    /// receive errors as [`Uart::read`] when the pending byte was corrupted.
    pub fn try_read(&mut self) -> Result<u8> {
        if self.available() {
            Self::take_byte(self.regs())
        } else {
            Err(Error::WouldBlock)
        }
    }

    /// Blocks until the transmit register is empty and then sends one byte.
    ///
    /// Only the data register is written; the byte is still queued in the
    /// shift register when this function returns.
    ///
    /// # Errors
    ///
    /// This implementation currently always returns `Ok`.
    pub fn write(&mut self, byte: u8) -> Result<()> {
        let regs = self.regs();

        while regs.ucsr0a().read().udre0().bit_is_clear() {}

        // SAFETY: UDR is a plain data register that accepts any byte value.
        regs.udr0().write(|w| unsafe { w.bits(byte) });

        Ok(())
    }

    /// Sends every byte of `bytes` in order.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Uart::write`].
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<()> {
        for &byte in bytes {
            self.write(byte)?;
        }

        Ok(())
    }

    /// Waits until the shift register has finished the last frame and clears
    /// the transmit complete flag.
    ///
    /// This function does not flush any software buffer; the driver does not
    /// use one. It is only useful to know when the line has become idle.
    pub fn flush(&mut self) {
        let regs = self.regs();

        while regs.ucsr0a().read().txc0().bit_is_clear() {}

        // Writing a one to TXC clears it; the remaining bits are already zero
        // because U2X and multi-processor mode are never enabled.
        regs.ucsr0a().write(|w| w.txc0().set_bit());
    }

    /// Returns the PAC register block of this instance.
    fn regs(&self) -> &Regs {
        // SAFETY: `self.regs` comes from a PAC pointer constant and `id` was
        // validated in `new`. The block is a static hardware mapping, so the
        // reference stays valid for the whole program.
        unsafe { &*self.regs }
    }

    /// Reads one byte and reports the error flags captured with it.
    fn take_byte(regs: &Regs) -> Result<u8> {
        let status = regs.ucsr0a().read();
        let byte = regs.udr0().read().bits();

        if status.dor0().bit_is_set() {
            return Err(Error::Overrun);
        }

        if status.fe0().bit_is_set() {
            return Err(Error::Framing);
        }

        if status.upe0().bit_is_set() {
            return Err(Error::Parity);
        }

        Ok(byte)
    }

    /// Applies the reset-time configuration: 8N1, async, TX and RX enabled.
    fn init_hardware(&self, ubrr: u16) {
        let regs = self.regs();

        regs.ucsr0b()
            .write(|w| w.txen0().clear_bit().rxen0().clear_bit());
        regs.ucsr0a().write(|w| w.u2x0().clear_bit());

        interrupts::free(|| {
            // SAFETY: `ubrr` was checked to fit into the 12-bit UBRR field,
            // so no reserved bits are set.
            regs.ubrr0().write(|w| unsafe { w.bits(ubrr) });
        });

        regs.ucsr0c().write(|w| {
            w.umsel0()
                .usart_async()
                .upm0()
                .disabled()
                .usbs0()
                .stop1()
                .ucsz0()
                .chr8()
                .ucpol0()
                .rising_edge()
        });

        regs.ucsr0b()
            .write(|w| w.txen0().set_bit().rxen0().set_bit());
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        self.regs()
            .ucsr0b()
            .write(|w| w.txen0().clear_bit().rxen0().clear_bit());
    }
}
