//! Interrupt-driven USART driver.
//!
//! [`Uart`] configures a USART for 8N1 asynchronous communication and owns the
//! transmit and receive pins. Reception and transmission are buffered by
//! interrupt handlers: [`Uart::write`] queues a byte and returns as soon as the
//! transmit buffer has room, and [`Uart::read`] blocks until a received byte is
//! available.
//!
//! The buffer sizes are const parameters. Supported values are 8, 16, 32, and
//! 64 bytes:
//!
//! ```ignore
//! let uart = Uart::<32, 32>::new(0, tx, rx, 115_200.baud())?;
//! ```
//!
//! The defaults are 16 bytes for both directions. The driver enables the
//! receive-complete interrupt and, while data is pending, the
//! data-register-empty interrupt.

use uvi_hal::irq as interrupts;
use uvi_hal::uart as hal;

mod baud;
mod bufs;
mod irq;
mod pins;

use self::baud::ubrr_value;
use self::bufs::Buffers;

use crate::{Baud, Error, Result};

type Handler = fn(u8, u16);
type HandlerTable = [Option<Handler>; bufs::SLOTS];

/// Receive-complete handler registered for one USART slot.
static mut RX_HANDLER: HandlerTable = [None; bufs::SLOTS];

/// Data-register-empty handler registered for one USART slot.
static mut TX_HANDLER: HandlerTable = [None; bufs::SLOTS];

/// Registers the buffer handlers of one instance.
fn set_handlers<B: Buffers>(id: u8) {
    let index = bufs::slot(id);

    interrupts::free(|| {
        // SAFETY: the handler table is only written with interrupts disabled
        // and the slot is in range.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HANDLER))[index] = Some(B::rx_isr);
            (*core::ptr::addr_of_mut!(TX_HANDLER))[index] = Some(B::tx_isr);
        }
    });
}

/// Clears the handlers of one instance.
fn clear_handlers(id: u8) {
    let index = bufs::slot(id);

    interrupts::free(|| {
        // SAFETY: the handler table is only written with interrupts disabled
        // and the slot is in range.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HANDLER))[index] = None;
            (*core::ptr::addr_of_mut!(TX_HANDLER))[index] = None;
        }
    });
}

/// Receive-complete interrupt entry point.
pub(crate) fn rx_isr(id: u8, base: u16) {
    let index = bufs::slot(id);

    // SAFETY: the table is only read from the interrupt and written with
    // interrupts disabled for this slot.
    let handler = unsafe { (*core::ptr::addr_of_mut!(RX_HANDLER))[index] };

    if let Some(handler) = handler {
        handler(id, base);
    }
}

/// Data-register-empty interrupt entry point.
pub(crate) fn tx_isr(id: u8, base: u16) {
    let index = bufs::slot(id);

    // SAFETY: the table is only read from the interrupt and written with
    // interrupts disabled for this slot.
    let handler = unsafe { (*core::ptr::addr_of_mut!(TX_HANDLER))[index] };

    if let Some(handler) = handler {
        handler(id, base);
    }
}

/// Converts a captured status byte into a result.
const fn frame_result(byte: u8, status: u8) -> Result<u8> {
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

/// A USART configured for 8N1 asynchronous communication.
///
/// `RX` and `TX` are the receive and transmit buffer capacities. Supported
/// values are 8, 16, 32, and 64 bytes. The defaults are 16 bytes.
pub struct Uart<const RX: usize = 16, const TX: usize = 16> {
    id: u8,
    base: u16,
    _pins: pins::Pins,
    baud: Baud,
    reset: fn(u8),
}

impl<const RX: usize, const TX: usize> Uart<RX, TX>
where
    Self: Buffers,
{
    /// Creates a buffered USART instance.
    ///
    /// `tx` and `rx` must match the board pin numbers of the selected USART.
    /// The TX pin is configured as an output and the RX pin as an input. The
    /// receive interrupt is enabled immediately.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unknown USART id or a pin
    /// pair that does not match the id, [`Error::InvalidBaud`] when the baud
    /// rate cannot be represented, and any error reported while configuring
    /// the pins.
    pub fn new(
        id: u8,
        tx: impl Into<crate::gpio::Pin>,
        rx: impl Into<crate::gpio::Pin>,
        baud: Baud,
    ) -> Result<Self> {
        let pins = pins::Pins::new(id, tx, rx)?;
        let ubrr = ubrr_value(baud)?;
        let base = hal::base(id).ok_or(Error::InvalidArgument)?;

        if !hal::init(base, ubrr) {
            return Err(Error::InvalidArgument);
        }

        <Self as Buffers>::reset(id);
        set_handlers::<Self>(id);
        hal::enable_rx_interrupt(base, true);

        Ok(Self {
            id,
            base,
            _pins: pins,
            baud,
            reset: <Self as Buffers>::reset,
        })
    }

    /// Changes the baud rate.
    ///
    /// Do not call this while a frame is being transmitted or received: the
    /// hardware has no buffer that would preserve the current frame.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidBaud`] when the rate cannot be generated. The
    /// previous baud rate stays active in that case.
    pub fn baud(&mut self, baud: Baud) -> Result<()> {
        let ubrr = ubrr_value(baud)?;

        if !hal::set_baud(self.base, ubrr) {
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

    /// Returns the receive buffer capacity in bytes.
    #[must_use]
    pub const fn rx_capacity(&self) -> usize {
        <Self as Buffers>::RX_CAP
    }

    /// Returns the transmit buffer capacity in bytes.
    #[must_use]
    pub const fn tx_capacity(&self) -> usize {
        <Self as Buffers>::TX_CAP
    }

    /// Returns `true` when a received byte is waiting.
    #[must_use]
    pub fn available(&self) -> bool {
        <Self as Buffers>::available(self.id)
    }

    /// Blocks until a byte has been received.
    ///
    /// A byte that arrived with an error is discarded and the error is
    /// returned instead. If the receive buffer overflowed, the next call
    /// returns [`Error::Overrun`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::Overrun`], [`Error::Framing`] or [`Error::Parity`]
    /// when the corresponding flag was captured for the received frame.
    pub fn read(&mut self) -> Result<u8> {
        loop {
            match self.try_read() {
                Err(Error::WouldBlock) => core::hint::spin_loop(),
                result => return result,
            }
        }
    }

    /// Reads a byte if one is already available.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WouldBlock`] when no byte is waiting, and the same
    /// receive errors as [`Uart::read`] when a buffered frame was corrupted.
    pub fn try_read(&mut self) -> Result<u8> {
        let id = self.id;
        let frame = interrupts::free(|| {
            if <Self as Buffers>::take_overrun(id) {
                return Err(Error::Overrun);
            }

            <Self as Buffers>::rx_pop(id).ok_or(Error::WouldBlock)
        })?;

        frame_result(frame.0, frame.1)
    }

    /// Queues one byte for transmission.
    ///
    /// The call returns as soon as the byte is in the transmit buffer, without
    /// waiting for it to leave the wire. It blocks only while the buffer is
    /// full.
    ///
    /// # Errors
    ///
    /// This implementation always returns `Ok`.
    pub fn write(&mut self, byte: u8) -> Result<()> {
        loop {
            if self.try_write(byte).is_ok() {
                return Ok(());
            }

            core::hint::spin_loop();
        }
    }

    /// Queues one byte for transmission if the buffer has room.
    ///
    /// # Errors
    ///
    /// Returns [`Error::WouldBlock`] when the transmit buffer is full.
    pub fn try_write(&mut self, byte: u8) -> Result<()> {
        let id = self.id;
        let base = self.base;

        // Fast path: nothing is queued and the hardware can take the byte
        // immediately. This avoids a critical section and one interrupt for
        // the common single-byte case.
        if <Self as Buffers>::tx_empty(id) && hal::tx_ready(base) {
            hal::write_now(base, byte);
            return Ok(());
        }

        let queued = interrupts::free(|| <Self as Buffers>::tx_push(id, byte));

        if queued {
            hal::enable_tx_interrupt(base, true);
            Ok(())
        } else {
            Err(Error::WouldBlock)
        }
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

    /// Waits until the transmit buffer is empty and the last frame has left
    /// the shift register.
    pub fn flush(&mut self) {
        let id = self.id;

        while !<Self as Buffers>::tx_empty(id) {
            core::hint::spin_loop();
        }

        hal::flush(self.base);
    }
}

impl<const RX: usize, const TX: usize> Drop for Uart<RX, TX> {
    fn drop(&mut self) {
        hal::enable_rx_interrupt(self.base, false);
        hal::enable_tx_interrupt(self.base, false);
        hal::disable(self.base);
        clear_handlers(self.id);
        (self.reset)(self.id);
    }
}
