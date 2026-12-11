//! High-level USART driver.
//!
//! [`Uart`] configures a USART for 8N1 asynchronous communication and owns
//! the transmit and receive pins for as long as it exists. Baud rates are
//! validated and converted in this layer; register access and blocking waits
//! live in the low-level HAL.
//!
//! The driver enables no interrupts and keeps no receive buffer.

use una_hal::uart as hal;

use crate::gpio::{Mode, Pin};
use crate::{Baud, Error, Result};

/// The largest value that fits into the 12-bit `UBRR` register.
const UBRR_MAX: u32 = 0x0FFF;

/// Returns the configured CPU clock in hertz.
#[cfg(feature = "clock")]
#[inline]
const fn cpu_hz() -> u32 {
    crate::clock::Clock::cpu().as_hz()
}

/// Returns the configured CPU clock in hertz.
#[cfg(not(feature = "clock"))]
#[inline]
const fn cpu_hz() -> u32 {
    una_hal::clock::CPU_HZ
}

/// Computes the `UBRR` divisor for a baud rate.
///
/// `U2X` is always zero, so the divisor is `CPU_HZ / (16 * baud) - 1`.
fn ubrr_value(baud: Baud) -> Result<u16> {
    let rate = baud.as_baud();
    let scaled = rate.checked_mul(16).ok_or(Error::InvalidBaud)?;
    let divisor = cpu_hz().checked_div(scaled).ok_or(Error::InvalidBaud)?;
    let ubrr = divisor.checked_sub(1).ok_or(Error::InvalidBaud)?;

    if ubrr > UBRR_MAX {
        return Err(Error::InvalidBaud);
    }

    u16::try_from(ubrr).map_err(|_| Error::InvalidBaud)
}

/// A USART configured for 8N1 asynchronous communication.
pub struct Uart {
    id: u8,
    _pins: (Pin, Pin),
    baud: Baud,
}

impl Uart {
    /// Creates a USART instance.
    ///
    /// `pins` is `(tx, rx)` and must match the Arduino pin numbers of the
    /// selected USART: `(1, 0)` for USART0 on the `ATmega328P`/`ATmega2560`
    /// and for the single USART1 on the `ATmega32U4`, plus `(18, 19)`,
    /// `(16, 17)` and `(14, 15)` for USART1 to USART3 on the `ATmega2560`.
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
        let (tx, rx) = hal::pins(id).ok_or(Error::InvalidArgument)?;

        if pins.0.number() != tx || pins.1.number() != rx {
            return Err(Error::InvalidArgument);
        }

        let ubrr = ubrr_value(baud)?;

        pins.0.mode(Mode::Output)?;
        pins.1.mode(Mode::Input)?;

        if !hal::init(id, ubrr) {
            return Err(Error::InvalidArgument);
        }

        Ok(Self {
            id,
            _pins: pins,
            baud,
        })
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

        if !hal::set_baud(self.id, ubrr) {
            return Err(Error::InvalidBaud);
        }

        self.baud = baud;

        Ok(())
    }

    /// Returns the configured baud rate.
    #[must_use]
    pub const fn get_baud(&self) -> Baud {
        self.baud
    }

    /// Returns `true` when a received byte is waiting in the data register.
    #[must_use]
    pub fn available(&self) -> bool {
        hal::available(self.id)
    }

    /// Blocks until a byte has been received.
    ///
    /// A byte that arrived with an error is discarded and the error is
    /// returned instead.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Overrun`], [`Error::Framing`] or [`Error::Parity`]
    /// when the corresponding hardware flag was set for the received frame.
    pub fn read(&mut self) -> Result<u8> {
        while !hal::available(self.id) {}

        self.take()
    }

    /// Reads a byte if one is already available.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WouldBlock`] when no byte is waiting, and the same
    /// receive errors as [`Uart::read`] when the pending byte was corrupted.
    pub fn try_read(&mut self) -> Result<u8> {
        self.take()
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
        hal::write(self.id, byte);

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
    /// The driver keeps no software buffer, so this only reports when the
    /// line has become idle.
    pub fn flush(&mut self) {
        hal::flush(self.id);
    }

    /// Reads one byte and reports the error flags captured with it.
    ///
    /// The status and data registers are sampled together, so an error flag
    /// always belongs to the byte that is returned.
    fn take(&self) -> Result<u8> {
        let Some((byte, status)) = hal::read_frame(self.id) else {
            return Err(Error::WouldBlock);
        };

        if status & hal::DATA_OVERRUN != 0 {
            return Err(Error::Overrun);
        }

        if status & hal::FRAME_ERROR != 0 {
            return Err(Error::Framing);
        }

        if status & hal::PARITY_ERROR != 0 {
            return Err(Error::Parity);
        }

        Ok(byte)
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        hal::disable(self.id);
    }
}
