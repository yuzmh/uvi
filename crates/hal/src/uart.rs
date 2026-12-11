//! Raw USART register operations.
//!
//! The registers of every classic AVR USART use the same layout below
//! `UCSRxA`, so this layer addresses an instance by its base address. The
//! high-level driver resolves the instance id once and keeps the base address,
//! which removes a device lookup from the receive and transmit hot paths.
//!
//! All functions are non-blocking except [`init`], [`set_baud`] and [`flush`].
//! Frame format is fixed to 8 data bits, no parity, one stop bit and the normal
//! (non-doubled) speed mode.

use crate::irq;
use crate::mcu;

/// Receive-complete flag in the raw status byte.
pub const RX_COMPLETE: u8 = 0x80;

/// Transmit-complete flag in the raw status byte.
pub const TX_COMPLETE: u8 = 0x40;

/// Data-register-empty flag in the raw status byte.
pub const DATA_EMPTY: u8 = 0x20;

/// Frame-error flag for the last received frame.
pub const FRAME_ERROR: u8 = 0x10;

/// Data-overrun flag for the receive buffer.
pub const DATA_OVERRUN: u8 = 0x08;

/// Parity-error flag for the last received frame.
pub const PARITY_ERROR: u8 = 0x04;

/// Offset of `UCSRxB` from `UCSRxA`.
const CONTROL: u16 = 1;

/// Offset of `UCSRxC` from `UCSRxA`.
const FORMAT: u16 = 2;

/// Offset of `UBRRx` from `UCSRxA`.
const BAUD: u16 = 4;

/// Offset of `UDRx` from `UCSRxA`.
const DATA: u16 = 6;

/// The largest value that fits into the 12-bit `UBRR` register.
const UBRR_MAX: u16 = 0x0FFF;

/// `RXCIE` bit of `UCSR` B: receive-complete interrupt enable.
const RXCIE: u8 = 0x80;

/// `RXEN` bit of `UCSR` B.
const RXEN: u8 = 0x10;

/// `TXEN` bit of `UCSR` B.
const TXEN: u8 = 0x08;

/// `UDRIE` bit of `UCSR` B: data-register-empty interrupt enable.
const UDRIE: u8 = 0x20;

/// `UCSZ1` and `UCSZ0` select 8 data bits; async, no parity, one stop bit.
const UCSR_C_8N1: u8 = 0x06;

/// Returns the number of USART instances.
#[must_use]
pub const fn count() -> u8 {
    mcu::uart_count()
}

/// Returns the `(tx, rx)` board pin numbers of a USART instance.
///
/// Returns `None` for an id that the selected MCU does not provide.
#[must_use]
pub const fn pins(id: u8) -> Option<(u8, u8)> {
    mcu::uart_pins(id)
}

/// Returns the register block base address of a USART instance.
#[must_use]
pub const fn base(id: u8) -> Option<u16> {
    match mcu::uart(id) {
        Some(uart) => Some(uart.base),
        None => None,
    }
}

/// Reads a volatile byte register.
#[inline]
unsafe fn read(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
#[inline]
unsafe fn write(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Applies the 8N1 configuration and the `UBRR` divisor.
///
/// Returns `false` when `ubrr` does not fit into the 12-bit register.
#[inline]
#[must_use]
pub fn init(base: u16, ubrr: u16) -> bool {
    if ubrr > UBRR_MAX {
        return false;
    }

    // SAFETY: `base` is a fixed USART register block.
    unsafe {
        write(base + CONTROL, 0);
        write(base, 0);
    }

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`; the register is written as two adjacent bytes.
        unsafe {
            write(base + BAUD, ubrr.to_le_bytes()[0]);
            write(base + BAUD + 1, ubrr.to_le_bytes()[1]);
        }
    });

    // SAFETY: both registers belong to the same fixed USART block.
    unsafe {
        write(base + FORMAT, UCSR_C_8N1);
        write(base + CONTROL, RXEN | TXEN);
    }

    true
}

/// Writes a new `UBRR` divisor without changing the frame format.
///
/// Returns `false` when `ubrr` does not fit into the 12-bit register.
#[inline]
#[must_use]
pub fn set_baud(base: u16, ubrr: u16) -> bool {
    if ubrr > UBRR_MAX {
        return false;
    }

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`; the register is written as two adjacent bytes.
        unsafe {
            write(base + BAUD, ubrr.to_le_bytes()[0]);
            write(base + BAUD + 1, ubrr.to_le_bytes()[1]);
        }
    });

    true
}

/// Enables or disables the receive-complete interrupt.
#[inline]
pub fn enable_rx_interrupt(base: u16, enabled: bool) {
    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    let current = unsafe { read(base + CONTROL) };
    let next = if enabled {
        current | RXCIE
    } else {
        current & !RXCIE
    };

    // SAFETY: only the `RXCIE` bit changes.
    unsafe { write(base + CONTROL, next) };
}

/// Enables or disables the data-register-empty interrupt.
#[inline]
pub fn enable_tx_interrupt(base: u16, enabled: bool) {
    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    let current = unsafe { read(base + CONTROL) };
    let next = if enabled {
        current | UDRIE
    } else {
        current & !UDRIE
    };

    // SAFETY: only the `UDRIE` bit changes.
    unsafe { write(base + CONTROL, next) };
}

/// Returns `true` when the data register can accept a byte.
#[inline]
#[must_use]
pub fn tx_ready(base: u16) -> bool {
    // SAFETY: `base` is the fixed status register of the instance.
    (unsafe { read(base) } & DATA_EMPTY) != 0
}

/// Writes one byte without waiting for the data register.
///
/// The caller must check [`tx_ready`] first.
#[inline]
pub fn write_now(base: u16, byte: u8) {
    // SAFETY: `base + DATA` is the fixed data register of the instance.
    unsafe { write(base + DATA, byte) };
}

/// Reads one received byte and its status without entering a critical
/// section.
///
/// The caller must already run with interrupts disabled or be the receive
/// interrupt itself. Returns `None` when no byte is waiting. Reading the data
/// register clears the receive and error flags.
#[inline]
#[must_use]
pub fn read_frame_now(base: u16) -> Option<(u8, u8)> {
    // SAFETY: both registers belong to the same fixed USART block and the
    // caller excludes concurrent reads.
    unsafe {
        let status = read(base);

        if (status & RX_COMPLETE) == 0 {
            return None;
        }

        Some((read(base + DATA), status))
    }
}

/// Waits until the shift register has finished the last frame.
#[inline]
pub fn flush(base: u16) {
    // SAFETY: `base` is the fixed status register of the instance.
    while (unsafe { read(base) } & TX_COMPLETE) == 0 {}

    // Writing a one to `TXC` clears it; the remaining bits stay zero because
    // the doubled-speed and multi-processor modes are never enabled.
    // SAFETY: `base` is the fixed status register of the instance.
    unsafe { write(base, TX_COMPLETE) };
}

/// Disables the transmitter and receiver.
#[inline]
pub fn disable(base: u16) {
    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    unsafe { write(base + CONTROL, 0) };
}
