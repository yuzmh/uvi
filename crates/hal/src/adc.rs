//! Raw analog-to-digital converter register operations.
//!
//! The converter runs with `AVcc` as its reference and right-adjusted results,
//! so a sample is a 10-bit value in `0..=1023` proportional to `AVcc`. The
//! conversion clock is the CPU clock divided by 128, which keeps the ADC clock
//! inside its recommended range for the default 16 MHz parts.
//!
//! [`init`] enables the converter, [`select`] chooses the multiplexer input and
//! [`disable`] powers it down again. A conversion started by [`read`] waits for
//! the hardware, so it blocks for roughly 13 ADC clock cycles (about 100 us at
//! 16 MHz / 128). The channel numbers used here are raw ADC indices; mapping an
//! Arduino-style pin number to a channel is [`map`]'s job.

use crate::pac::device::{ADC, adc};

/// `ADEN` with `ADPS = 7`, the `/128` conversion clock prescaler.
const ADCSRA_CONFIG: u8 = 0x80 | 0x07;

/// The start-conversion bit in `ADCSRA`.
const ADSC: u8 = 0x40;

/// The `AVcc` reference selection in `ADMUX`.
const REFS_AVCC: u8 = 0x40;

/// Returns the ADC register block.
#[inline]
const fn regs() -> &'static adc::RegisterBlock {
    // SAFETY: `ADC::ptr()` is the fixed data-space address of the ADC block.
    // The pointer is valid for the whole program and is only used for MMIO.
    unsafe { &*ADC::ptr() }
}

/// Maps an Arduino-style pin number to its ADC channel.
#[must_use]
#[cfg(feature = "atmega328p")]
pub const fn map(number: u8) -> Option<u8> {
    match number {
        14..=19 => Some(number - 14),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its ADC channel.
///
/// `A0..A5` are pins 18..23. The `ATmega32U4` also routes ADC8..13 to digital
/// pins 4, 6, 8, 9, 10 and 12, so those numbers map to the same channels as
/// the Leonardo `A6..A11` aliases.
#[must_use]
#[cfg(feature = "atmega32u4")]
pub const fn map(number: u8) -> Option<u8> {
    match number {
        4 => Some(8),
        6 => Some(10),
        8 => Some(11),
        9 => Some(12),
        10 => Some(13),
        12 => Some(9),
        18 => Some(7),
        19 => Some(6),
        20 => Some(5),
        21 => Some(4),
        22 => Some(1),
        23 => Some(0),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its ADC channel.
#[must_use]
#[cfg(feature = "atmega2560")]
pub const fn map(number: u8) -> Option<u8> {
    match number {
        54..=61 => Some(number - 54),
        62..=69 => Some(8 + (number - 62)),
        _ => None,
    }
}

/// Enables the converter with the `AVcc` reference and the `/128` clock.
#[inline]
pub fn init() {
    // SAFETY: `ADCSRA` is a valid MMIO register. Writing the full byte enables
    // the converter, clears the start bit and leaves auto-trigger and the
    // interrupt disabled.
    unsafe { regs().adcsra().write(|w| w.bits(ADCSRA_CONFIG)) };
}

/// Selects a raw ADC channel and disables its digital input buffer.
///
/// Only the channel bits are used, so callers should pass a value returned by
/// [`map`].
#[inline]
pub fn select(channel: u8) {
    let regs = regs();

    // The `ATmega32U4` exposes channels 0..13 through a five-bit `MUX` field.
    // The other supported devices keep the channel in the low three bits and
    // use `MUX5` for the upper bank.
    #[cfg(feature = "atmega32u4")]
    let mux = channel & 0x1F;
    #[cfg(not(feature = "atmega32u4"))]
    let mux = channel & 0x07;

    // SAFETY: `ADMUX` is a valid MMIO register. `REFS` selects `AVcc` and
    // `ADLAR` stays clear for a right-adjusted result.
    unsafe { regs.admux().write(|w| w.bits(REFS_AVCC | mux)) };

    #[cfg(feature = "atmega2560")]
    {
        // SAFETY: `ADCSRB` and the `DIDR` registers are valid MMIO registers.
        // Only the `MUX5` bit and the bit of the selected channel change.
        unsafe {
            regs.adcsrb()
                .modify(|r, w| w.bits((r.bits() & !0x08) | (((channel >> 3) & 0x01) << 3)));

            if channel < 8 {
                regs.didr0()
                    .modify(|r, w| w.bits(r.bits() | (1 << channel)));
            } else if channel < 16 {
                regs.didr2()
                    .modify(|r, w| w.bits(r.bits() | (1 << (channel - 8))));
            }
        }
    }

    #[cfg(feature = "atmega328p")]
    unsafe {
        // SAFETY: `DIDR0` is a valid MMIO register; only the bit of the
        // selected channel changes.
        regs.didr0().modify(|r, w| w.bits(r.bits() | (1 << mux)));
    }

    #[cfg(feature = "atmega32u4")]
    unsafe {
        // SAFETY: `ADCSRB` and the two `DIDR` registers are valid MMIO
        // registers. `MUX5` stays clear because the single-ended channels
        // used here all fit into the five-bit `MUX` field.
        regs.adcsrb().modify(|r, w| w.bits(r.bits() & !0x20));

        if channel < 8 {
            regs.didr0()
                .modify(|r, w| w.bits(r.bits() | (1 << channel)));
        } else {
            regs.didr2()
                .modify(|r, w| w.bits(r.bits() | (1 << (channel - 8))));
        }
    }
}

/// Powers the converter down.
#[inline]
pub fn disable() {
    // SAFETY: `ADCSRA` is a valid MMIO register; clearing `ADEN` stops the
    // converter and leaves the prescaler at its reset value.
    unsafe { regs().adcsra().write(|w| w.bits(0)) };
}

/// Starts one conversion and returns its right-adjusted 10-bit result.
///
/// The call waits until the hardware clears the start bit, so it does not time
/// out. It is not reentrant: do not call it from an interrupt handler while the
/// main program may also be converting.
#[must_use]
#[inline]
pub fn read() -> u16 {
    let regs = regs();

    // SAFETY: `ADCSRA` is a valid MMIO register; only the start bit is set and
    // the remaining control bits keep their configured values.
    unsafe { regs.adcsra().modify(|r, w| w.bits(r.bits() | ADSC)) };

    while regs.adcsra().read().bits() & ADSC != 0 {
        core::hint::spin_loop();
    }

    // Reading the 16-bit data register in one operation also releases the lock
    // on `ADCL`.
    regs.adc().read().bits()
}
