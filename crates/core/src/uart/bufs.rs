//! UART ring buffers supplied by the caller.
//!
//! A [`UartBuffers`] value is placed in a `static` with [`uart_buffers!`] and
//! passed to [`crate::uart::Uart::new`]. One buffer set belongs to exactly one
//! UART instance, so multi-USART MCUs do not reserve memory for unused ports.

use core::cell::UnsafeCell;

use uvi_hal::irq as interrupts;
use uvi_hal::uart as hal;

/// Number of USART instances on the selected MCU.
pub(super) const SLOTS: usize = uvi_hal::uart::count() as usize;

/// Returns the instance slot, saturating unknown ids to zero.
#[inline]
pub(super) fn slot(id: u8) -> usize {
    let index = usize::from(id);

    if index < SLOTS { index } else { 0 }
}

/// Ring buffers for one UART instance.
///
/// The capacities supported by [`crate::uart::Uart`] are 8, 16, 32, and 64
/// bytes. Use [`uart_buffers!`](crate::uart_buffers) to declare one:
///
/// ```ignore
/// uvi::uart_buffers!(UART0_BUFFERS, 32);
/// let uart = Uart::new(0, tx, rx, 115_200.baud(), &UART0_BUFFERS)?;
/// ```
pub struct UartBuffers<const N: usize> {
    rx_head: UnsafeCell<u8>,
    rx_tail: UnsafeCell<u8>,
    rx_overflow: UnsafeCell<bool>,
    rx_data: UnsafeCell<[u8; N]>,
    rx_status: UnsafeCell<[u8; N]>,
    tx_head: UnsafeCell<u8>,
    tx_tail: UnsafeCell<u8>,
    tx_data: UnsafeCell<[u8; N]>,
    claimed: UnsafeCell<bool>,
}

impl<const N: usize> Default for UartBuffers<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> UartBuffers<N> {
    /// Creates an empty buffer set.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            rx_head: UnsafeCell::new(0),
            rx_tail: UnsafeCell::new(0),
            rx_overflow: UnsafeCell::new(false),
            rx_data: UnsafeCell::new([0; N]),
            rx_status: UnsafeCell::new([0; N]),
            tx_head: UnsafeCell::new(0),
            tx_tail: UnsafeCell::new(0),
            tx_data: UnsafeCell::new([0; N]),
            claimed: UnsafeCell::new(false),
        }
    }

    /// Claims the buffer for one UART instance.
    pub(super) fn claim(&self) -> bool {
        interrupts::free(|| {
            // SAFETY: the claim bit is only accessed with interrupts disabled.
            unsafe {
                let claimed = &mut *self.claimed.get();

                if *claimed {
                    false
                } else {
                    *claimed = true;
                    true
                }
            }
        })
    }

    /// Releases the buffer.
    pub(super) fn release(&self) {
        interrupts::free(|| {
            // SAFETY: the claim bit is only accessed with interrupts disabled.
            unsafe { *self.claimed.get() = false }
        });
    }
}

// SAFETY: every mutation goes through a critical section, the UART interrupt,
// or a single-byte atomic access. `Uart::new` rejects a second claim.
unsafe impl<const N: usize> Sync for UartBuffers<N> {}

/// Operations implemented for the supported capacities.
pub trait Buffers {
    const CAP: usize;

    fn reset(&self);
    fn available(&self) -> bool;
    fn take_overrun(&self) -> bool;
    fn rx_pop(&self) -> Option<(u8, u8)>;
    fn tx_push(&self, byte: u8) -> bool;
    fn tx_empty(&self) -> bool;
    fn rx_isr(&self, base: u16);
    fn tx_isr(&self, base: u16);
}

/// Returns the power-of-two ring mask.
#[inline]
const fn mask<const N: usize>() -> u8 {
    (N - 1).to_le_bytes()[0]
}

/// Resets all indices.
fn reset<const N: usize>(buffers: &UartBuffers<N>) {
    interrupts::free(|| {
        // SAFETY: every access is serialised by the critical section.
        unsafe {
            *buffers.rx_head.get() = 0;
            *buffers.rx_tail.get() = 0;
            *buffers.rx_overflow.get() = false;
            *buffers.tx_head.get() = 0;
            *buffers.tx_tail.get() = 0;
        }
    });
}

/// Returns `true` when a received byte is waiting.
fn available<const N: usize>(buffers: &UartBuffers<N>) -> bool {
    // SAFETY: both indices are single bytes, so each load is atomic. The
    // producer only advances `rx_head`.
    unsafe { *buffers.rx_head.get() != *buffers.rx_tail.get() }
}

/// Takes and clears the overflow flag. The caller disables interrupts.
fn take_overrun<const N: usize>(buffers: &UartBuffers<N>) -> bool {
    // SAFETY: the caller runs inside an interrupt-free section.
    unsafe {
        let flagged = *buffers.rx_overflow.get();
        *buffers.rx_overflow.get() = false;
        flagged
    }
}

/// Pushes one received frame, setting the overflow flag when full.
fn rx_push<const N: usize>(buffers: &UartBuffers<N>, byte: u8, status: u8) {
    let mask = mask::<N>();

    // SAFETY: the receive interrupt is the only concurrent writer.
    unsafe {
        let head = *buffers.rx_head.get();
        let next = (head + 1) & mask;

        if next == *buffers.rx_tail.get() {
            *buffers.rx_overflow.get() = true;
            return;
        }

        *buffers.rx_data.get().cast::<u8>().add(usize::from(head)) = byte;
        *buffers.rx_status.get().cast::<u8>().add(usize::from(head)) = status;
        *buffers.rx_head.get() = next;
    }
}

/// Pops one received frame. The caller disables interrupts.
fn rx_pop<const N: usize>(buffers: &UartBuffers<N>) -> Option<(u8, u8)> {
    let mask = mask::<N>();

    // SAFETY: the caller runs inside an interrupt-free section.
    unsafe {
        let tail = *buffers.rx_tail.get();
        let head = *buffers.rx_head.get();

        if head == tail {
            return None;
        }

        let byte = *buffers.rx_data.get().cast::<u8>().add(usize::from(tail));
        let status = *buffers.rx_status.get().cast::<u8>().add(usize::from(tail));
        *buffers.rx_tail.get() = (tail + 1) & mask;

        Some((byte, status))
    }
}

/// Pushes one transmit byte. The caller disables interrupts.
fn tx_push<const N: usize>(buffers: &UartBuffers<N>, byte: u8) -> bool {
    let mask = mask::<N>();

    // SAFETY: the caller runs inside an interrupt-free section.
    unsafe {
        let head = *buffers.tx_head.get();
        let next = (head + 1) & mask;

        if next == *buffers.tx_tail.get() {
            return false;
        }

        *buffers.tx_data.get().cast::<u8>().add(usize::from(head)) = byte;
        *buffers.tx_head.get() = next;

        true
    }
}

/// Pops one transmit byte from the interrupt.
fn tx_pop<const N: usize>(buffers: &UartBuffers<N>) -> Option<u8> {
    let mask = mask::<N>();

    // SAFETY: the transmit interrupt is the only concurrent reader.
    unsafe {
        let tail = *buffers.tx_tail.get();
        let head = *buffers.tx_head.get();

        if head == tail {
            return None;
        }

        let byte = *buffers.tx_data.get().cast::<u8>().add(usize::from(tail));
        *buffers.tx_tail.get() = (tail + 1) & mask;

        Some(byte)
    }
}

/// Returns `true` when the transmit buffer is empty.
fn tx_empty<const N: usize>(buffers: &UartBuffers<N>) -> bool {
    // SAFETY: both indices are single bytes and reads are atomic.
    unsafe { *buffers.tx_head.get() == *buffers.tx_tail.get() }
}

/// Receive-complete interrupt body.
fn rx_isr<const N: usize>(buffers: &UartBuffers<N>, base: u16) {
    if let Some((byte, status)) = hal::read_frame_now(base) {
        rx_push(buffers, byte, status);
    }
}

/// Data-register-empty interrupt body.
fn tx_isr<const N: usize>(buffers: &UartBuffers<N>, base: u16) {
    // SAFETY: the transmit interrupt is the only concurrent reader.
    match tx_pop(buffers) {
        Some(byte) => hal::write_now(base, byte),
        None => hal::enable_tx_interrupt(base, false),
    }
}

/// Implements [`Buffers`] for one supported capacity.
macro_rules! impl_buffers {
    ($n:literal) => {
        impl Buffers for UartBuffers<$n> {
            const CAP: usize = $n;

            fn reset(&self) {
                reset(self);
            }

            fn available(&self) -> bool {
                available(self)
            }

            fn take_overrun(&self) -> bool {
                take_overrun(self)
            }

            fn rx_pop(&self) -> Option<(u8, u8)> {
                rx_pop(self)
            }

            fn tx_push(&self, byte: u8) -> bool {
                tx_push(self, byte)
            }

            fn tx_empty(&self) -> bool {
                tx_empty(self)
            }

            fn rx_isr(&self, base: u16) {
                rx_isr(self, base);
            }

            fn tx_isr(&self, base: u16) {
                tx_isr(self, base);
            }
        }
    };
}

impl_buffers!(8);
impl_buffers!(16);
impl_buffers!(32);
impl_buffers!(64);
