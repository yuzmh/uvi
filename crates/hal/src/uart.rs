//! Raw USART register operations.
//!
//! The operations configure and drive one of the USART peripherals with plain
//! integers: the caller passes the instance id, a precomputed `UBRR` divisor,
//! and raw status bits. Baud-rate calculation, pin ownership, and error
//! mapping live in `una-core`.
//!
//! Each USART is configured for 8 data bits, no parity, one stop bit and the
//! normal (non-doubled) speed mode. All operations are blocking and enable no
//! interrupts.

use crate::irq;
use crate::pac::device;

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

/// The register block layout shared by every USART instance.
type Regs = device::usart0::RegisterBlock;

/// The largest value that fits into the 12-bit `UBRR` register.
const UBRR_MAX: u16 = 0x0FFF;

/// Returns the register block of the selected USART instance.
#[inline]
const fn regs(id: u8) -> Option<&'static Regs> {
    let ptr = match id {
        0 => device::USART0::ptr().cast::<Regs>(),
        #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
        1 => device::USART1::ptr().cast::<Regs>(),
        #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
        2 => device::USART2::ptr().cast::<Regs>(),
        #[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
        3 => device::USART3::ptr().cast::<Regs>(),
        _ => return None,
    };

    // SAFETY: the pointer comes from a PAC constant for a peripheral that
    // exists exactly once, so the block is a valid static hardware mapping.
    Some(unsafe { &*ptr })
}

/// Returns the `(tx, rx)` Arduino pin numbers of a USART instance.
///
/// Returns `None` for an id that the selected MCU does not provide.
#[cfg(feature = "atmega328p")]
#[must_use]
pub const fn pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        _ => None,
    }
}

/// Returns the `(tx, rx)` Arduino pin numbers of a USART instance.
///
/// Returns `None` for an id that the selected MCU does not provide.
#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
#[must_use]
pub const fn pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        1 => Some((18, 19)),
        2 => Some((16, 17)),
        3 => Some((14, 15)),
        _ => None,
    }
}

/// Applies the 8N1 configuration and the `UBRR` divisor.
///
/// Returns `false` for an unknown id or when `ubrr` does not fit into the
/// 12-bit register.
#[inline]
#[must_use]
pub fn init(id: u8, ubrr: u16) -> bool {
    let Some(regs) = regs(id) else {
        return false;
    };

    if ubrr > UBRR_MAX {
        return false;
    }

    regs.ucsr0b()
        .write(|w| w.txen0().clear_bit().rxen0().clear_bit());
    regs.ucsr0a().write(|w| w.u2x0().clear_bit());

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`, so reserved bits stay clear.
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

    true
}

/// Writes a new `UBRR` divisor without changing the frame format.
///
/// Returns `false` for an unknown id or when `ubrr` does not fit into the
/// 12-bit register.
#[inline]
#[must_use]
pub fn set_baud(id: u8, ubrr: u16) -> bool {
    let Some(regs) = regs(id) else {
        return false;
    };

    if ubrr > UBRR_MAX {
        return false;
    }

    irq::free(|| {
        // SAFETY: the 12-bit `UBRR` field accepts any value that was checked
        // against `UBRR_MAX`, so reserved bits stay clear.
        regs.ubrr0().write(|w| unsafe { w.bits(ubrr) });
    });

    true
}

/// Returns `true` when a received byte is waiting in the data register.
///
/// Returns `false` for an unknown id.
#[inline]
#[must_use]
pub fn available(id: u8) -> bool {
    regs(id).is_some_and(|regs| regs.ucsr0a().read().rxc0().bit_is_set())
}

/// Blocks until a byte has been received and returns it.
///
/// Reading the data register clears the receive and error flags. Returns `0`
/// for an unknown id.
#[inline]
#[must_use]
pub fn read(id: u8) -> u8 {
    let Some(regs) = regs(id) else {
        return 0;
    };

    while regs.ucsr0a().read().rxc0().bit_is_clear() {}

    regs.udr0().read().bits()
}

/// Returns the raw `UCSR` status bits.
///
/// Returns `0` for an unknown id.
#[inline]
#[must_use]
pub fn status(id: u8) -> u8 {
    regs(id).map_or(0, |regs| regs.ucsr0a().read().bits())
}

/// Blocks until the data register is empty and writes one byte.
///
/// An unknown id is ignored.
#[inline]
pub fn write(id: u8, byte: u8) {
    let Some(regs) = regs(id) else {
        return;
    };

    while regs.ucsr0a().read().udre0().bit_is_clear() {}

    // SAFETY: `UDR` is a plain data register that accepts any byte value.
    regs.udr0().write(|w| unsafe { w.bits(byte) });
}

/// Waits until the shift register has finished the last frame.
///
/// The transmit-complete flag is cleared afterwards. An unknown id is
/// ignored.
#[inline]
pub fn flush(id: u8) {
    let Some(regs) = regs(id) else {
        return;
    };

    while regs.ucsr0a().read().txc0().bit_is_clear() {}

    // Writing a one to `TXC` clears it; the remaining bits stay zero because
    // the doubled-speed and multi-processor modes are never enabled.
    regs.ucsr0a().write(|w| w.txc0().set_bit());
}

/// Disables the transmitter and receiver.
///
/// An unknown id is ignored.
#[inline]
pub fn disable(id: u8) {
    let Some(regs) = regs(id) else {
        return;
    };

    regs.ucsr0b()
        .write(|w| w.txen0().clear_bit().rxen0().clear_bit());
}
