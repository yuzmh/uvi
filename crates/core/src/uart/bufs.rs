//! Ring buffers and interrupt bodies for the UART driver.
//!
//! Each supported buffer size has its own static storage. The generic
//! [`crate::uart::Uart`] type selects one of these sets at compile time, so a
//! firmware only pays for the capacities it instantiates.

use uvi_hal::uart as hal;

/// Number of USART instances on the selected MCU.
pub(super) const SLOTS: usize = uvi_hal::uart::count() as usize;

/// Returns the instance slot, saturating unknown ids to zero.
#[inline]
pub(super) fn slot(id: u8) -> usize {
    let index = usize::from(id);

    if index < SLOTS { index } else { 0 }
}

/// Buffer operations selected by the `Uart` const parameters.
pub trait Buffers: Sized {
    /// Receive capacity in bytes.
    const RX_CAP: usize;
    /// Transmit capacity in bytes.
    const TX_CAP: usize;

    fn reset(id: u8);
    fn available(id: u8) -> bool;
    fn take_overrun(id: u8) -> bool;
    fn rx_pop(id: u8) -> Option<(u8, u8)>;
    fn tx_push(id: u8, byte: u8) -> bool;
    fn tx_empty(id: u8) -> bool;
    fn rx_isr(id: u8, base: u16);
    fn tx_isr(id: u8, base: u16);
}

/// Defines one static buffer set and its accessors.
macro_rules! buffers {
    ($name:ident, $rx:literal, $tx:literal) => {
        mod $name {
            use super::hal;
            use super::slot;

            const RX_CAP: usize = $rx;
            const TX_CAP: usize = $tx;
            const RX_MASK: u8 = (RX_CAP - 1).to_le_bytes()[0];
            const TX_MASK: u8 = (TX_CAP - 1).to_le_bytes()[0];

            static mut RX_HEAD: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut RX_TAIL: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut RX_OVERFLOW: [bool; super::SLOTS] = [false; super::SLOTS];
            static mut RX_DATA: [[u8; RX_CAP]; super::SLOTS] = [[0; RX_CAP]; super::SLOTS];
            static mut RX_STATUS: [[u8; RX_CAP]; super::SLOTS] = [[0; RX_CAP]; super::SLOTS];

            static mut TX_HEAD: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut TX_TAIL: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut TX_DATA: [[u8; TX_CAP]; super::SLOTS] = [[0; TX_CAP]; super::SLOTS];

            /// Resets one instance.
            pub(super) fn reset(id: u8) {
                let index = slot(id);

                uvi_hal::irq::free(|| {
                    // SAFETY: index is in range and no interrupt can observe a
                    // partial reset.
                    unsafe {
                        (*core::ptr::addr_of_mut!(RX_HEAD))[index] = 0;
                        (*core::ptr::addr_of_mut!(RX_TAIL))[index] = 0;
                        (*core::ptr::addr_of_mut!(RX_OVERFLOW))[index] = false;
                        (*core::ptr::addr_of_mut!(TX_HEAD))[index] = 0;
                        (*core::ptr::addr_of_mut!(TX_TAIL))[index] = 0;
                    }
                });
            }

            /// Returns `true` when a received byte is waiting.
            pub(super) fn available(id: u8) -> bool {
                let index = slot(id);

                // SAFETY: both indices are single bytes, so each load is
                // atomic. The producer only advances `RX_HEAD`.
                unsafe {
                    (*core::ptr::addr_of_mut!(RX_HEAD))[index]
                        != (*core::ptr::addr_of_mut!(RX_TAIL))[index]
                }
            }

            /// Takes and clears the overflow flag.
            pub(super) fn take_overrun(id: u8) -> bool {
                let index = slot(id);

                uvi_hal::irq::free(|| {
                    // SAFETY: the flag is a single byte accessed with interrupts
                    // disabled.
                    unsafe {
                        let flagged = (*core::ptr::addr_of_mut!(RX_OVERFLOW))[index];
                        (*core::ptr::addr_of_mut!(RX_OVERFLOW))[index] = false;
                        flagged
                    }
                })
            }

            /// Pushes one received frame, setting the overflow flag when full.
            unsafe fn rx_push(id: u8, byte: u8, status: u8) {
                let index = slot(id);

                // SAFETY: the slot is in range and the caller serialises access
                // with the receive interrupt.
                unsafe {
                    let head = (*core::ptr::addr_of_mut!(RX_HEAD))[index];
                    let next = (head + 1) & RX_MASK;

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
            pub(super) unsafe fn rx_pop(id: u8) -> Option<(u8, u8)> {
                let index = slot(id);

                // SAFETY: the slot is in range and access is serialised by the
                // interrupts.
                unsafe {
                    let tail = (*core::ptr::addr_of_mut!(RX_TAIL))[index];
                    let head = (*core::ptr::addr_of_mut!(RX_HEAD))[index];

                    if head == tail {
                        return None;
                    }

                    let byte = (*core::ptr::addr_of_mut!(RX_DATA))[index][usize::from(tail)];
                    let status = (*core::ptr::addr_of_mut!(RX_STATUS))[index][usize::from(tail)];
                    (*core::ptr::addr_of_mut!(RX_TAIL))[index] = (tail + 1) & RX_MASK;

                    Some((byte, status))
                }
            }

            /// Pushes one transmit byte.
            pub(super) unsafe fn tx_push(id: u8, byte: u8) -> bool {
                let index = slot(id);

                // SAFETY: the slot is in range and access is serialised by the
                // interrupts.
                unsafe {
                    let head = (*core::ptr::addr_of_mut!(TX_HEAD))[index];
                    let next = (head + 1) & TX_MASK;

                    if next == (*core::ptr::addr_of_mut!(TX_TAIL))[index] {
                        return false;
                    }

                    (*core::ptr::addr_of_mut!(TX_DATA))[index][usize::from(head)] = byte;
                    (*core::ptr::addr_of_mut!(TX_HEAD))[index] = next;

                    true
                }
            }

            /// Pops one transmit byte.
            pub(super) unsafe fn tx_pop(id: u8) -> Option<u8> {
                let index = slot(id);

                // SAFETY: the slot is in range and access is serialised by the
                // interrupts.
                unsafe {
                    let tail = (*core::ptr::addr_of_mut!(TX_TAIL))[index];
                    let head = (*core::ptr::addr_of_mut!(TX_HEAD))[index];

                    if head == tail {
                        return None;
                    }

                    let byte = (*core::ptr::addr_of_mut!(TX_DATA))[index][usize::from(tail)];
                    (*core::ptr::addr_of_mut!(TX_TAIL))[index] = (tail + 1) & TX_MASK;

                    Some(byte)
                }
            }

            /// Returns `true` when the transmit buffer is empty.
            pub(super) unsafe fn tx_empty(id: u8) -> bool {
                let index = slot(id);

                // SAFETY: both indices are single bytes and access is serialised
                // by the interrupts.
                unsafe {
                    (*core::ptr::addr_of_mut!(TX_HEAD))[index]
                        == (*core::ptr::addr_of_mut!(TX_TAIL))[index]
                }
            }

            /// Receive-complete interrupt body.
            pub(super) fn rx_isr(id: u8, base: u16) {
                if let Some((byte, status)) = hal::read_frame_now(base) {
                    // SAFETY: the receive interrupt is the only concurrent
                    // writer of this slot.
                    unsafe { rx_push(id, byte, status) };
                }
            }

            /// Data-register-empty interrupt body.
            pub(super) fn tx_isr(id: u8, base: u16) {
                // SAFETY: the transmit interrupt is the only concurrent reader
                // of this slot.
                match unsafe { tx_pop(id) } {
                    Some(byte) => hal::write_now(base, byte),
                    None => hal::enable_tx_interrupt(base, false),
                }
            }
        }
    };
}

buffers!(bufs8x8, 8, 8);
buffers!(bufs8x16, 8, 16);
buffers!(bufs8x32, 8, 32);
buffers!(bufs8x64, 8, 64);

buffers!(bufs16x8, 16, 8);
buffers!(bufs16x16, 16, 16);
buffers!(bufs16x32, 16, 32);
buffers!(bufs16x64, 16, 64);

buffers!(bufs32x8, 32, 8);
buffers!(bufs32x16, 32, 16);
buffers!(bufs32x32, 32, 32);
buffers!(bufs32x64, 32, 64);

buffers!(bufs64x8, 64, 8);
buffers!(bufs64x16, 64, 16);
buffers!(bufs64x32, 64, 32);
buffers!(bufs64x64, 64, 64);

/// Implements [`Buffers`] for one supported capacity pair.
macro_rules! impl_buffers {
    ($rx:literal, $tx:literal, $module:ident) => {
        impl Buffers for super::Uart<$rx, $tx> {
            const RX_CAP: usize = $rx;
            const TX_CAP: usize = $tx;

            fn reset(id: u8) {
                $module::reset(id);
            }

            fn available(id: u8) -> bool {
                $module::available(id)
            }

            fn take_overrun(id: u8) -> bool {
                $module::take_overrun(id)
            }

            fn rx_pop(id: u8) -> Option<(u8, u8)> {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe { $module::rx_pop(id) }
            }

            fn tx_push(id: u8, byte: u8) -> bool {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe { $module::tx_push(id, byte) }
            }

            fn tx_empty(id: u8) -> bool {
                // SAFETY: both indices are single bytes and reads are atomic.
                unsafe { $module::tx_empty(id) }
            }

            fn rx_isr(id: u8, base: u16) {
                $module::rx_isr(id, base);
            }

            fn tx_isr(id: u8, base: u16) {
                $module::tx_isr(id, base);
            }
        }
    };
}

impl_buffers!(8, 8, bufs8x8);
impl_buffers!(8, 16, bufs8x16);
impl_buffers!(8, 32, bufs8x32);
impl_buffers!(8, 64, bufs8x64);

impl_buffers!(16, 8, bufs16x8);
impl_buffers!(16, 16, bufs16x16);
impl_buffers!(16, 32, bufs16x32);
impl_buffers!(16, 64, bufs16x64);

impl_buffers!(32, 8, bufs32x8);
impl_buffers!(32, 16, bufs32x16);
impl_buffers!(32, 32, bufs32x32);
impl_buffers!(32, 64, bufs32x64);

impl_buffers!(64, 8, bufs64x8);
impl_buffers!(64, 16, bufs64x16);
impl_buffers!(64, 32, bufs64x32);
impl_buffers!(64, 64, bufs64x64);
