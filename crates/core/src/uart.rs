//! Interrupt-driven USART driver.
//!
//! [`Uart`] configures a USART for 8N1 asynchronous communication and owns the
//! transmit and receive pins. Reception and transmission are buffered by
//! interrupt handlers: [`Uart::write`] queues a byte and returns as soon as the
//! transmit buffer has room, and [`Uart::read`] blocks until a received byte is
//! available.
//!
//! The driver enables the receive-complete interrupt and, while data is
//! pending, the data-register-empty interrupt. It enables no global state
//! beyond one ring buffer per USART instance. Baud rates are validated and
//! converted in this layer; register access lives in the low-level HAL.

use una_hal::irq;
use una_hal::uart as hal;

use crate::arith::divmod_u32;
use crate::gpio::{Mode, Pin};
use crate::{Baud, Error, Result};

/// Capacity of each receive ring buffer in bytes.
#[cfg(feature = "uart-buffers-32")]
pub const RX_CAPACITY: usize = 32;

/// Capacity of each receive ring buffer in bytes.
#[cfg(not(feature = "uart-buffers-32"))]
pub const RX_CAPACITY: usize = 16;

/// Capacity of each transmit ring buffer in bytes.
#[cfg(feature = "uart-buffers-32")]
pub const TX_CAPACITY: usize = 32;

/// Capacity of each transmit ring buffer in bytes.
#[cfg(not(feature = "uart-buffers-32"))]
pub const TX_CAPACITY: usize = 16;

/// Mask for the power-of-two ring buffers.
const MASK: u8 = if RX_CAPACITY == 16 { 0x0F } else { 0x1F };

/// Number of USART instances on the selected MCU.
const SLOTS: usize = una_hal::uart::count() as usize;

/// Receive write index, one per instance.
static mut RX_HEAD: [u8; SLOTS] = [0; SLOTS];

/// Receive read index, one per instance.
static mut RX_TAIL: [u8; SLOTS] = [0; SLOTS];

/// Set when a byte arrived with a full receive buffer.
static mut RX_OVERFLOW: [bool; SLOTS] = [false; SLOTS];

/// Received bytes.
static mut RX_DATA: [[u8; RX_CAPACITY]; SLOTS] = [[0; RX_CAPACITY]; SLOTS];

/// Status byte captured with each received byte.
static mut RX_STATUS: [[u8; RX_CAPACITY]; SLOTS] = [[0; RX_CAPACITY]; SLOTS];

/// Transmit write index, one per instance.
static mut TX_HEAD: [u8; SLOTS] = [0; SLOTS];

/// Transmit read index, one per instance.
static mut TX_TAIL: [u8; SLOTS] = [0; SLOTS];

/// Queued transmit bytes.
static mut TX_DATA: [[u8; TX_CAPACITY]; SLOTS] = [[0; TX_CAPACITY]; SLOTS];

/// Returns the instance slot, saturating unknown ids to zero.
#[inline]
fn slot(id: u8) -> usize {
    let index = usize::from(id);

    if index < SLOTS { index } else { 0 }
}

/// Pushes one received frame, dropping it and setting the overflow flag when
/// the buffer is full.
///
/// # Safety
///
/// Runs from the receive interrupt or inside an interrupt-free section.
#[inline]
unsafe fn rx_push(id: u8, byte: u8, status: u8) {
    let index = slot(id);
    // SAFETY: index is in range and access is serialised by the interrupts.
    unsafe {
        let head = (*core::ptr::addr_of_mut!(RX_HEAD))[index];
        let next = (head + 1) & MASK;

        if next == (*core::ptr::addr_of_mut!(RX_TAIL))[index] {
            (*core::ptr::addr_of_mut!(RX_OVERFLOW))[index] = true;
            return;
        }

        (*core::ptr::addr_of_mut!(RX_DATA))[index][usize::from(head)] = byte;
        (*core::ptr::addr_of_mut!(RX_STATUS))[index][usize::from(head)] = status;
        (*core::ptr::addr_of_mut!(RX_HEAD))[index] = next;
    }
}

/// Pops one received frame.
///
/// # Safety
///
/// Runs inside an interrupt-free section.
#[inline]
unsafe fn rx_pop(id: u8) -> Option<(u8, u8)> {
    let index = slot(id);

    // SAFETY: index is in range and access is serialised by the interrupts.
    unsafe {
        let tail = (*core::ptr::addr_of_mut!(RX_TAIL))[index];
        let head = (*core::ptr::addr_of_mut!(RX_HEAD))[index];

        if head == tail {
            return None;
        }

        let byte = (*core::ptr::addr_of_mut!(RX_DATA))[index][usize::from(tail)];
        let status = (*core::ptr::addr_of_mut!(RX_STATUS))[index][usize::from(tail)];
        (*core::ptr::addr_of_mut!(RX_TAIL))[index] = (tail + 1) & MASK;

        Some((byte, status))
    }
}

/// Pushes one byte into the transmit buffer.
///
/// # Safety
///
/// Runs inside an interrupt-free section.
#[inline]
unsafe fn tx_push(id: u8, byte: u8) -> bool {
    let index = slot(id);

    // SAFETY: index is in range and access is serialised by the interrupts.
    unsafe {
        let head = (*core::ptr::addr_of_mut!(TX_HEAD))[index];
        let next = (head + 1) & MASK;

        if next == (*core::ptr::addr_of_mut!(TX_TAIL))[index] {
            return false;
        }

        (*core::ptr::addr_of_mut!(TX_DATA))[index][usize::from(head)] = byte;
        (*core::ptr::addr_of_mut!(TX_HEAD))[index] = next;

        true
    }
}

/// Pops one transmit byte.
///
/// # Safety
///
/// Runs from the transmit interrupt or inside an interrupt-free section.
#[inline]
unsafe fn tx_pop(id: u8) -> Option<u8> {
    let index = slot(id);

    // SAFETY: index is in range and access is serialised by the interrupts.
    unsafe {
        let tail = (*core::ptr::addr_of_mut!(TX_TAIL))[index];
        let head = (*core::ptr::addr_of_mut!(TX_HEAD))[index];

        if head == tail {
            return None;
        }

        let byte = (*core::ptr::addr_of_mut!(TX_DATA))[index][usize::from(tail)];
        (*core::ptr::addr_of_mut!(TX_TAIL))[index] = (tail + 1) & MASK;

        Some(byte)
    }
}

/// Returns `true` when the transmit buffer is empty.
///
/// # Safety
///
/// Runs inside an interrupt-free section.
#[inline]
unsafe fn tx_empty(id: u8) -> bool {
    let index = slot(id);
    // SAFETY: index is in range and access is serialised by the interrupts.
    unsafe {
        (*core::ptr::addr_of_mut!(TX_HEAD))[index] == (*core::ptr::addr_of_mut!(TX_TAIL))[index]
    }
}

/// Resets both buffers of an instance.
fn reset(id: u8) {
    let index = slot(id);

    irq::free(|| {
        // SAFETY: index is in range and no interrupt can observe a partial
        // reset.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HEAD))[index] = 0;
            (*core::ptr::addr_of_mut!(RX_TAIL))[index] = 0;
            (*core::ptr::addr_of_mut!(RX_OVERFLOW))[index] = false;
            (*core::ptr::addr_of_mut!(TX_HEAD))[index] = 0;
            (*core::ptr::addr_of_mut!(TX_TAIL))[index] = 0;
        }
    });
}

/// Receive-complete interrupt body.
pub(crate) fn rx_isr(id: u8, base: u16) {
    if let Some((byte, status)) = hal::read_frame_now(base) {
        // SAFETY: the interrupt handler is the only concurrent writer.
        unsafe { rx_push(id, byte, status) };
    }
}

/// Data-register-empty interrupt body.
pub(crate) fn tx_isr(id: u8, base: u16) {
    match unsafe { tx_pop(id) } {
        Some(byte) => hal::write_now(base, byte),
        None => hal::enable_tx_interrupt(base, false),
    }
}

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

    if scaled == 0 {
        return Err(Error::InvalidBaud);
    }

    let divisor = divmod_u32(cpu_hz(), scaled).0;
    let ubrr = divisor.checked_sub(1).ok_or(Error::InvalidBaud)?;

    if ubrr > UBRR_MAX {
        return Err(Error::InvalidBaud);
    }

    u16::try_from(ubrr).map_err(|_| Error::InvalidBaud)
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
pub struct Uart {
    id: u8,
    base: u16,
    _pins: (Pin, Pin),
    baud: Baud,
}

impl Uart {
    /// Creates a buffered USART instance.
    ///
    /// `pins` is `(tx, rx)` and must match the board pin numbers of the
    /// selected USART. The TX pin is configured as an output and the RX pin as
    /// an input. The receive interrupt is enabled immediately.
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
        let base = hal::base(id).ok_or(Error::InvalidArgument)?;

        pins.0.mode(Mode::Output)?;
        pins.1.mode(Mode::Input)?;

        if !hal::init(base, ubrr) {
            return Err(Error::InvalidArgument);
        }

        reset(id);
        hal::enable_rx_interrupt(base, true);

        Ok(Self {
            id,
            base,
            _pins: pins,
            baud,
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

    /// Returns the capacity of the receive buffer in bytes.
    #[must_use]
    pub const fn rx_capacity(&self) -> usize {
        RX_CAPACITY
    }

    /// Returns the capacity of the transmit buffer in bytes.
    #[must_use]
    pub const fn tx_capacity(&self) -> usize {
        TX_CAPACITY
    }

    /// Returns `true` when a received byte is waiting.
    #[must_use]
    pub fn available(&self) -> bool {
        let index = slot(self.id);

        // SAFETY: both indices are single bytes, so each load is atomic. The
        // producer only advances `RX_HEAD`, which makes a stale read
        // conservative.
        unsafe {
            (*core::ptr::addr_of_mut!(RX_HEAD))[index] != (*core::ptr::addr_of_mut!(RX_TAIL))[index]
        }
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
        let frame = irq::free(|| {
            // SAFETY: interrupts are disabled and the index is in range.
            unsafe {
                if (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot(id)] {
                    (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot(id)] = false;
                    return Err(Error::Overrun);
                }

                rx_pop(id).ok_or(Error::WouldBlock)
            }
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
        // SAFETY: `tx_empty` only reads single-byte indices.
        if unsafe { tx_empty(id) } && hal::tx_ready(base) {
            hal::write_now(base, byte);
            return Ok(());
        }

        let queued = irq::free(|| {
            // SAFETY: interrupts are disabled and the index is in range.
            unsafe { tx_push(id, byte) }
        });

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

        // SAFETY: the head is stable while `flush` runs and the tail only
        // advances, so polling both single-byte indices is safe.
        while !unsafe { tx_empty(id) } {
            core::hint::spin_loop();
        }

        hal::flush(self.base);
    }
}

impl Drop for Uart {
    fn drop(&mut self) {
        hal::enable_rx_interrupt(self.base, false);
        hal::enable_tx_interrupt(self.base, false);
        hal::disable(self.base);
        reset(self.id);
    }
}
