//! Raw USART register operations.
//!
//! The operations configure and drive a USART instance with plain integers:
//! the caller passes the instance id, a precomputed `UBRR` divisor, and raw
//! status bits. Baud-rate calculation, pin ownership, and error mapping live
//! in `una-core`.
//!
//! Every classic AVR USART uses the same register layout below `UCSRxA`, so
//! the driver is shared by every supported device. Each instance is
//! configured for 8 data bits, no parity, one stop bit and the normal
//! (non-doubled) speed mode. All operations are blocking and enable no
//! interrupts. The `ATmega32U4` exposes only USART1, which is addressed as
//! instance 0.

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

/// `RXEN` bit of `UCSR` B.
const RXEN: u8 = 0x10;

/// `RXCIE` bit of `UCSR` B: receive-complete interrupt enable.
const RXCIE: u8 = 0x80;

/// `UDRIE` bit of `UCSR` B: data-register-empty interrupt enable.
const UDRIE: u8 = 0x20;

/// `TXEN` bit of `UCSR` B.
const TXEN: u8 = 0x08;

/// `UCSZ1` and `UCSZ0` select 8 data bits; async, no parity, one stop bit.
const UCSR_C_8N1: u8 = 0x06;

/// Returns the base address of a USART instance.
#[inline]
const fn regs(id: u8) -> Option<u16> {
    match mcu::uart(id) {
        Some(uart) => Some(uart.base),
        None => None,
    }
}

/// Reads a volatile byte register.
#[inline]
unsafe fn read_reg(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
#[inline]
unsafe fn write_reg(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Returns the number of USART instances.
#[must_use]
pub const fn count() -> u8 {
    mcu::uart_count()
}

/// Enables or disables the receive-complete interrupt.
#[inline]
pub fn enable_rx_interrupt(id: u8, enabled: bool) {
    let Some(base) = regs(id) else {
        return;
    };

    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    let current = unsafe { read_reg(base + CONTROL) };
    let next = if enabled {
        current | RXCIE
    } else {
        current & !RXCIE
    };

    // SAFETY: only the `RXCIE` bit changes.
    unsafe { write_reg(base + CONTROL, next) };
}

/// Enables or disables the data-register-empty interrupt.
#[inline]
pub fn enable_tx_interrupt(id: u8, enabled: bool) {
    let Some(base) = regs(id) else {
        return;
    };

    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    let current = unsafe { read_reg(base + CONTROL) };
    let next = if enabled {
        current | UDRIE
    } else {
        current & !UDRIE
    };

    // SAFETY: only the `UDRIE` bit changes.
    unsafe { write_reg(base + CONTROL, next) };
}

/// Returns `true` when the data register can accept a byte.
#[inline]
#[must_use]
pub fn tx_ready(id: u8) -> bool {
    regs(id).is_some_and(|base| {
        // SAFETY: `base` is the fixed status register of the instance.
        (unsafe { read_reg(base) } & DATA_EMPTY) != 0
    })
}

/// Writes one byte without waiting for the data register.
///
/// The caller must check [`tx_ready`] first.
#[inline]
pub fn write_now(id: u8, byte: u8) {
    if let Some(base) = regs(id) {
        // SAFETY: `base + DATA` is the fixed data register of the instance.
        unsafe { write_reg(base + DATA, byte) };
    }
}

/// Returns the `(tx, rx)` board pin numbers of a USART instance.
///
/// Returns `None` for an id that the selected MCU does not provide.
#[must_use]
pub const fn pins(id: u8) -> Option<(u8, u8)> {
    mcu::uart_pins(id)
}

/// Applies the 8N1 configuration and the `UBRR` divisor.
///
/// Returns `false` for an unknown id or when `ubrr` does not fit into the
/// 12-bit register.
#[inline]
#[must_use]
pub fn init(id: u8, ubrr: u16) -> bool {
    let Some(base) = regs(id) else {
        return false;
    };

    if ubrr > UBRR_MAX {
        return false;
    }

    // SAFETY: `base` comes from the selected chip's fixed USART block.
    unsafe {
        write_reg(base + CONTROL, 0);
        write_reg(base, 0);
    }

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`; the register is written as two adjacent bytes.
        unsafe {
            write_reg(base + BAUD, ubrr.to_le_bytes()[0]);
            write_reg(base + BAUD + 1, ubrr.to_le_bytes()[1]);
        }
    });

    // SAFETY: both registers belong to the same fixed USART block.
    unsafe {
        write_reg(base + FORMAT, UCSR_C_8N1);
        write_reg(base + CONTROL, RXEN | TXEN);
    }

    true
}

/// Writes a new `UBRR` divisor without changing the frame format.
///
/// Returns `false` for an unknown id or when `ubrr` does not fit into the
/// 12-bit register.
#[inline]
#[must_use]
pub fn set_baud(id: u8, ubrr: u16) -> bool {
    let Some(base) = regs(id) else {
        return false;
    };

    if ubrr > UBRR_MAX {
        return false;
    }

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`; the register is written as two adjacent bytes.
        unsafe {
            write_reg(base + BAUD, ubrr.to_le_bytes()[0]);
            write_reg(base + BAUD + 1, ubrr.to_le_bytes()[1]);
        }
    });

    true
}

/// Returns `true` when a received byte is waiting in the data register.
///
/// Returns `false` for an unknown id.
#[inline]
#[must_use]
pub fn available(id: u8) -> bool {
    regs(id).is_some_and(|base| {
        // SAFETY: `base` is the fixed status register of the instance.
        (unsafe { read_reg(base) } & RX_COMPLETE) != 0
    })
}

/// Returns the raw `UCSR` status bits.
///
/// Returns `0` for an unknown id.
#[inline]
#[must_use]
pub fn status(id: u8) -> u8 {
    // SAFETY: `base` is the fixed status register of the instance.
    regs(id).map_or(0, |base| unsafe { read_reg(base) })
}

/// Reads one received byte together with the status captured with it.
///
/// The status and data registers are sampled inside one interrupt-free
/// section, so an error flag can never be paired with a later frame. Returns
/// `None` when no byte is waiting or the id is unknown. Reading the data
/// register clears the receive and error flags.
#[inline]
#[must_use]
pub fn read_frame(id: u8) -> Option<(u8, u8)> {
    irq::free(|| read_frame_now(id))
}

/// Reads one received byte and its status without entering a critical
/// section.
///
/// This is the receive-interrupt variant of [`read_frame`]: the caller must
/// already run with interrupts disabled (or be the receive interrupt itself).
#[inline]
#[must_use]
pub fn read_frame_now(id: u8) -> Option<(u8, u8)> {
    let base = regs(id)?;

    // SAFETY: both registers belong to the same fixed USART block and the
    // caller excludes concurrent reads.
    unsafe {
        let status = read_reg(base);

        if (status & RX_COMPLETE) == 0 {
            return None;
        }

        Some((read_reg(base + DATA), status))
    }
}

/// Blocks until a byte has been received and returns it.
///
/// Reading the data register clears the receive and error flags. Returns `0`
/// for an unknown id.
#[inline]
#[must_use]
pub fn read(id: u8) -> u8 {
    let Some(base) = regs(id) else {
        return 0;
    };

    // SAFETY: `base` is the fixed status register of the instance.
    while (unsafe { read_reg(base) } & RX_COMPLETE) == 0 {}

    // SAFETY: `base + DATA` is the fixed data register of the instance.
    unsafe { read_reg(base + DATA) }
}

/// Blocks until the data register is empty and writes one byte.
///
/// An unknown id is ignored.
#[inline]
pub fn write(id: u8, byte: u8) {
    let Some(base) = regs(id) else {
        return;
    };

    // SAFETY: `base` is the fixed status register of the instance, and its
    // contents come from the peripheral.
    while (unsafe { read_reg(base) } & DATA_EMPTY) == 0 {}

    // SAFETY: `base + DATA` is the fixed data register of the instance.
    unsafe { write_reg(base + DATA, byte) };
}

/// Waits until the shift register has finished the last frame.
///
/// The transmit-complete flag is cleared afterwards. An unknown id is
/// ignored.
#[inline]
pub fn flush(id: u8) {
    let Some(base) = regs(id) else {
        return;
    };

    // SAFETY: `base` is the fixed status register of the instance.
    while (unsafe { read_reg(base) } & TX_COMPLETE) == 0 {}

    // Writing a one to `TXC` clears it; the remaining bits stay zero because
    // the doubled-speed and multi-processor modes are never enabled.
    // SAFETY: `base` is the fixed status register of the instance.
    unsafe { write_reg(base, TX_COMPLETE) };
}

/// Disables the transmitter and receiver.
///
/// An unknown id is ignored.
#[inline]
pub fn disable(id: u8) {
    let Some(base) = regs(id) else {
        return;
    };

    // SAFETY: `base + CONTROL` is the fixed `UCSR` B register.
    unsafe { write_reg(base + CONTROL, 0) };
}
