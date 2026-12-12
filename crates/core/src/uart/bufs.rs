//! Ring buffers for the UART driver.
//!
//! Each supported capacity owns one static buffer set per USART slot. The
//! generic [`crate::uart::Uart`] selects the set at compile time; unused
//! capacities are removed by the linker.

use uvi_hal::uart as hal;

include!(concat!(env!("OUT_DIR"), "/uart_slots.rs"));

/// Number of USART instances implemented by the selected MCU.
const HARDWARE_SLOTS: usize = uvi_hal::uart::count() as usize;

/// Number of USART slots compiled into this firmware.
pub(super) const SLOTS: usize = if UART_SLOTS < HARDWARE_SLOTS {
    UART_SLOTS
} else {
    HARDWARE_SLOTS
};

/// Returns the instance slot, or `None` when the port is disabled.
#[inline]
pub(super) fn slot(id: u8) -> Option<usize> {
    let index = usize::from(id);

    if index < SLOTS { Some(index) } else { None }
}

/// Buffer operations selected by the `Uart` capacity.
pub trait Buffers {
    const CAP: usize;

    fn reset(slot: usize);
    fn available(slot: usize) -> bool;
    fn take_overrun(slot: usize) -> bool;
    fn rx_pop(slot: usize) -> Option<(u8, u8)>;
    fn tx_push(slot: usize, byte: u8) -> bool;
    fn tx_empty(slot: usize) -> bool;
    fn rx_isr(slot: usize, base: u16);
    fn tx_isr(slot: usize, base: u16);
}

/// Defines one capacity set.
macro_rules! buffers {
    ($module:ident, $cap:literal) => {
        mod $module {
            use super::hal;
            use uvi_hal::irq;

            const CAP: usize = $cap;
            const MASK: u8 = (CAP - 1).to_le_bytes()[0];

            static mut RX_HEAD: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut RX_TAIL: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut RX_OVERFLOW: [bool; super::SLOTS] = [false; super::SLOTS];
            static mut RX_DATA: [[u8; CAP]; super::SLOTS] = [[0; CAP]; super::SLOTS];
            static mut RX_STATUS: [[u8; CAP]; super::SLOTS] = [[0; CAP]; super::SLOTS];

            static mut TX_HEAD: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut TX_TAIL: [u8; super::SLOTS] = [0; super::SLOTS];
            static mut TX_DATA: [[u8; CAP]; super::SLOTS] = [[0; CAP]; super::SLOTS];

            pub(super) fn reset(slot: usize) {
                irq::free(|| {
                    // SAFETY: the slot is valid and no interrupt can observe a
                    // partial reset.
                    unsafe {
                        (*core::ptr::addr_of_mut!(RX_HEAD))[slot] = 0;
                        (*core::ptr::addr_of_mut!(RX_TAIL))[slot] = 0;
                        (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot] = false;
                        (*core::ptr::addr_of_mut!(TX_HEAD))[slot] = 0;
                        (*core::ptr::addr_of_mut!(TX_TAIL))[slot] = 0;
                    }
                });
            }

            pub(super) fn available(slot: usize) -> bool {
                // SAFETY: both indices are single bytes, so each load is
                // atomic. The producer only advances `RX_HEAD`.
                unsafe {
                    (*core::ptr::addr_of_mut!(RX_HEAD))[slot]
                        != (*core::ptr::addr_of_mut!(RX_TAIL))[slot]
                }
            }

            pub(super) fn take_overrun(slot: usize) -> bool {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe {
                    let flagged = (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot];
                    (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot] = false;
                    flagged
                }
            }

            unsafe fn rx_push(slot: usize, byte: u8, status: u8) {
                // SAFETY: the receive interrupt is the only concurrent writer.
                unsafe {
                    let head = (*core::ptr::addr_of_mut!(RX_HEAD))[slot];
                    let next = (head + 1) & MASK;

                    if next == (*core::ptr::addr_of_mut!(RX_TAIL))[slot] {
                        (*core::ptr::addr_of_mut!(RX_OVERFLOW))[slot] = true;
                        return;
                    }

                    (*core::ptr::addr_of_mut!(RX_DATA))[slot][usize::from(head)] = byte;
                    (*core::ptr::addr_of_mut!(RX_STATUS))[slot][usize::from(head)] = status;
                    (*core::ptr::addr_of_mut!(RX_HEAD))[slot] = next;
                }
            }

            pub(super) unsafe fn rx_pop(slot: usize) -> Option<(u8, u8)> {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe {
                    let tail = (*core::ptr::addr_of_mut!(RX_TAIL))[slot];
                    let head = (*core::ptr::addr_of_mut!(RX_HEAD))[slot];

                    if head == tail {
                        return None;
                    }

                    let byte = (*core::ptr::addr_of_mut!(RX_DATA))[slot][usize::from(tail)];
                    let status = (*core::ptr::addr_of_mut!(RX_STATUS))[slot][usize::from(tail)];
                    (*core::ptr::addr_of_mut!(RX_TAIL))[slot] = (tail + 1) & MASK;

                    Some((byte, status))
                }
            }

            pub(super) unsafe fn tx_push(slot: usize, byte: u8) -> bool {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe {
                    let head = (*core::ptr::addr_of_mut!(TX_HEAD))[slot];
                    let next = (head + 1) & MASK;

                    if next == (*core::ptr::addr_of_mut!(TX_TAIL))[slot] {
                        return false;
                    }

                    (*core::ptr::addr_of_mut!(TX_DATA))[slot][usize::from(head)] = byte;
                    (*core::ptr::addr_of_mut!(TX_HEAD))[slot] = next;

                    true
                }
            }

            unsafe fn tx_pop(slot: usize) -> Option<u8> {
                // SAFETY: the transmit interrupt is the only concurrent reader.
                unsafe {
                    let tail = (*core::ptr::addr_of_mut!(TX_TAIL))[slot];
                    let head = (*core::ptr::addr_of_mut!(TX_HEAD))[slot];

                    if head == tail {
                        return None;
                    }

                    let byte = (*core::ptr::addr_of_mut!(TX_DATA))[slot][usize::from(tail)];
                    (*core::ptr::addr_of_mut!(TX_TAIL))[slot] = (tail + 1) & MASK;

                    Some(byte)
                }
            }

            pub(super) fn tx_empty(slot: usize) -> bool {
                // SAFETY: both indices are single bytes and reads are atomic.
                unsafe {
                    (*core::ptr::addr_of_mut!(TX_HEAD))[slot]
                        == (*core::ptr::addr_of_mut!(TX_TAIL))[slot]
                }
            }

            pub(super) fn rx_isr(slot: usize, base: u16) {
                if let Some((byte, status)) = hal::read_frame_now(base) {
                    // SAFETY: the receive interrupt is the only concurrent
                    // writer of this slot.
                    unsafe { rx_push(slot, byte, status) };
                }
            }

            pub(super) fn tx_isr(slot: usize, base: u16) {
                // SAFETY: the transmit interrupt is the only concurrent reader
                // of this slot.
                match unsafe { tx_pop(slot) } {
                    Some(byte) => hal::write_now(base, byte),
                    None => hal::enable_tx_interrupt(base, false),
                }
            }
        }
    };
}

buffers!(bufs8, 8);
buffers!(bufs16, 16);
buffers!(bufs32, 32);
buffers!(bufs64, 64);

/// Implements [`Buffers`] for one capacity.
macro_rules! impl_buffers {
    ($cap:literal, $module:ident) => {
        impl Buffers for super::Uart<$cap> {
            const CAP: usize = $cap;

            fn reset(slot: usize) {
                $module::reset(slot);
            }

            fn available(slot: usize) -> bool {
                $module::available(slot)
            }

            fn take_overrun(slot: usize) -> bool {
                $module::take_overrun(slot)
            }

            fn rx_pop(slot: usize) -> Option<(u8, u8)> {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe { $module::rx_pop(slot) }
            }

            fn tx_push(slot: usize, byte: u8) -> bool {
                // SAFETY: the caller runs inside an interrupt-free section.
                unsafe { $module::tx_push(slot, byte) }
            }

            fn tx_empty(slot: usize) -> bool {
                $module::tx_empty(slot)
            }

            fn rx_isr(slot: usize, base: u16) {
                $module::rx_isr(slot, base);
            }

            fn tx_isr(slot: usize, base: u16) {
                $module::tx_isr(slot, base);
            }
        }
    };
}

impl_buffers!(8, bufs8);
impl_buffers!(16, bufs16);
impl_buffers!(32, bufs32);
impl_buffers!(64, bufs64);
