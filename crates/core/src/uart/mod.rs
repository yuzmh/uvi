//! Interrupt-driven USART driver.
//!
//! [`Uart`] configures a USART for 8N1 asynchronous communication and owns the
//! transmit and receive pins. Reception and transmission are buffered by
//! interrupt handlers: [`Uart::write`] queues a byte and returns as soon as the
//! transmit buffer has room, and [`Uart::read`] blocks until a received byte is
//! available.
//!
//! The caller supplies the ring buffers with [`uart_buffers!`] and passes them
//! to [`Uart::new`]. Supported capacities are 8, 16, 32, and 64 bytes:
//!
//! ```ignore
//! uvi::uart_buffers!(UART0_BUFFERS, 32);
//! let uart = Uart::<32>::new(0, tx, rx, 115_200.baud(), &UART0_BUFFERS)?;
//! ```
//!
//! The buffer belongs to one instance, so unused USARTs on multi-port MCUs do
//! not reserve memory.

use uvi_hal::irq as interrupts;
use uvi_hal::uart as hal;

mod baud;
mod bufs;
mod irq;
mod pins;

use self::baud::ubrr_value;
use self::bufs::Buffers;

use crate::{Baud, Error, Result};

pub use self::bufs::UartBuffers;

/// Declares the static ring buffers of one UART.
///
/// ```ignore
/// uvi::uart_buffers!(UART0_BUFFERS, 32);
/// ```
#[cfg(target_arch = "avr")]
#[macro_export]
macro_rules! uart_buffers {
    ($name:ident, $capacity:literal) => {
        /// UART ring buffers.
        static $name: $crate::uart::UartBuffers<$capacity> = $crate::uart::UartBuffers::new();
    };
}

/// Handler registered for one USART slot.
type Handler = fn(*mut (), u16);

/// Receive handler table.
static mut RX_HANDLER: [Option<Handler>; bufs::SLOTS] = [None; bufs::SLOTS];

/// Transmit handler table.
static mut TX_HANDLER: [Option<Handler>; bufs::SLOTS] = [None; bufs::SLOTS];

/// Buffer pointer table.
static mut BUFFERS: [*mut (); bufs::SLOTS] = [core::ptr::null_mut(); bufs::SLOTS];

/// Bitmap of claimed USART slots.
static mut CLAIMED: u8 = 0;

/// Claims one USART slot.
fn claim_slot(slot: usize) -> bool {
    interrupts::free(|| {
        // SAFETY: the bitmap is only accessed with interrupts disabled.
        unsafe {
            let mask = 1u8 << slot;

            if (*core::ptr::addr_of_mut!(CLAIMED)) & mask != 0 {
                false
            } else {
                (*core::ptr::addr_of_mut!(CLAIMED)) |= mask;
                true
            }
        }
    })
}

/// Releases one USART slot.
fn release_slot(slot: usize) {
    interrupts::free(|| {
        // SAFETY: the bitmap is only accessed with interrupts disabled.
        unsafe { (*core::ptr::addr_of_mut!(CLAIMED)) &= !(1u8 << slot) }
    });
}

/// Registers the handlers and buffer of one instance.
fn set_handlers<const N: usize>(slot: usize, buffers: &'static UartBuffers<N>)
where
    UartBuffers<N>: Buffers,
{
    let pointer = core::ptr::from_ref(buffers).cast_mut().cast::<()>();

    interrupts::free(|| {
        // SAFETY: the tables are only written with interrupts disabled and the
        // slot is in range.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HANDLER))[slot] = Some(rx_handler::<N>);
            (*core::ptr::addr_of_mut!(TX_HANDLER))[slot] = Some(tx_handler::<N>);
            (*core::ptr::addr_of_mut!(BUFFERS))[slot] = pointer;
        }
    });
}

/// Clears the handlers and buffer of one instance.
fn clear_handlers(slot: usize) {
    interrupts::free(|| {
        // SAFETY: the tables are only written with interrupts disabled and the
        // slot is in range.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HANDLER))[slot] = None;
            (*core::ptr::addr_of_mut!(TX_HANDLER))[slot] = None;
            (*core::ptr::addr_of_mut!(BUFFERS))[slot] = core::ptr::null_mut();
        }
    });
}

/// Receive-complete interrupt entry point.
pub(crate) fn rx_isr(slot: u8, base: u16) {
    let slot = usize::from(slot);

    // SAFETY: the table entries are written with interrupts disabled and the
    // pointer belongs to a live UART buffer.
    unsafe {
        let handler = (*core::ptr::addr_of_mut!(RX_HANDLER))[slot];
        let buffers = (*core::ptr::addr_of_mut!(BUFFERS))[slot];

        if let (Some(handler), false) = (handler, buffers.is_null()) {
            handler(buffers, base);
        }
    }
}

/// Data-register-empty interrupt entry point.
pub(crate) fn tx_isr(slot: u8, base: u16) {
    let slot = usize::from(slot);

    // SAFETY: the table entries are written with interrupts disabled and the
    // pointer belongs to a live UART buffer.
    unsafe {
        let handler = (*core::ptr::addr_of_mut!(TX_HANDLER))[slot];
        let buffers = (*core::ptr::addr_of_mut!(BUFFERS))[slot];

        if let (Some(handler), false) = (handler, buffers.is_null()) {
            handler(buffers, base);
        }
    }
}

/// Typed receive handler called through the table.
fn rx_handler<const N: usize>(pointer: *mut (), base: u16)
where
    UartBuffers<N>: Buffers,
{
    // SAFETY: the pointer is set from a `'static UartBuffers` in `new`.
    let buffers = unsafe { &*pointer.cast::<UartBuffers<N>>() };
    buffers.rx_isr(base);
}

/// Typed transmit handler called through the table.
fn tx_handler<const N: usize>(pointer: *mut (), base: u16)
where
    UartBuffers<N>: Buffers,
{
    // SAFETY: the pointer is set from a `'static UartBuffers` in `new`.
    let buffers = unsafe { &*pointer.cast::<UartBuffers<N>>() };
    buffers.tx_isr(base);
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
/// `N` is both the receive and transmit buffer capacity. Supported values are
/// 8, 16, 32, and 64 bytes; the default is 16. The buffers themselves are
/// supplied by the caller with [`uart_buffers!`].
pub struct Uart<const N: usize = 16> {
    slot: usize,
    base: u16,
    _pins: pins::Pins,
    baud: Baud,
    buffers: &'static UartBuffers<N>,
    reset: fn(&'static UartBuffers<N>),
    release: fn(&'static UartBuffers<N>),
}

impl<const N: usize> Uart<N>
where
    UartBuffers<N>: Buffers,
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
    /// rate cannot be represented, [`Error::Conflict`] when the USART or its
    /// buffer is already used by another UART, and any error reported while
    /// configuring the pins.
    pub fn new(
        id: u8,
        tx: impl Into<crate::gpio::Pin>,
        rx: impl Into<crate::gpio::Pin>,
        baud: Baud,
        buffers: &'static UartBuffers<N>,
    ) -> Result<Self> {
        let pins = pins::Pins::new(id, tx, rx)?;
        let ubrr = ubrr_value(baud)?;
        let base = hal::base(id).ok_or(Error::InvalidArgument)?;
        let slot = bufs::slot(id);

        if !claim_slot(slot) {
            return Err(Error::Conflict);
        }

        if !buffers.claim() {
            release_slot(slot);
            return Err(Error::Conflict);
        }

        if !hal::init(base, ubrr) {
            buffers.release();
            release_slot(slot);
            return Err(Error::InvalidArgument);
        }

        buffers.reset();
        set_handlers::<N>(slot, buffers);
        hal::enable_rx_interrupt(base, true);

        Ok(Self {
            slot,
            base,
            _pins: pins,
            baud,
            buffers,
            reset: <UartBuffers<N> as Buffers>::reset,
            release: UartBuffers::<N>::release,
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

    /// Returns the ring-buffer capacity in bytes.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        <UartBuffers<N> as Buffers>::CAP
    }

    /// Returns `true` when a received byte is waiting.
    #[must_use]
    pub fn available(&self) -> bool {
        self.buffers.available()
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
        let buffers = self.buffers;
        let frame = interrupts::free(|| {
            if buffers.take_overrun() {
                return Err(Error::Overrun);
            }

            buffers.rx_pop().ok_or(Error::WouldBlock)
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
        let base = self.base;
        let buffers = self.buffers;

        // Fast path: nothing is queued and the hardware can take the byte
        // immediately. This avoids a critical section and one interrupt for
        // the common single-byte case.
        if buffers.tx_empty() && hal::tx_ready(base) {
            hal::write_now(base, byte);
            return Ok(());
        }

        let queued = interrupts::free(|| buffers.tx_push(byte));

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
        let buffers = self.buffers;

        while !buffers.tx_empty() {
            core::hint::spin_loop();
        }

        hal::flush(self.base);
    }
}

impl<const N: usize> Drop for Uart<N> {
    fn drop(&mut self) {
        hal::enable_rx_interrupt(self.base, false);
        hal::enable_tx_interrupt(self.base, false);
        hal::disable(self.base);
        clear_handlers(self.slot);
        (self.reset)(self.buffers);
        (self.release)(self.buffers);
        release_slot(self.slot);
    }
}
