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
//! 16 MHz / 128). The channel numbers used here are raw ADC indices; mapping a
//! board pin number to a channel is [`map`]'s job.

use crate::mcu::{self, Adc, AdcKind};

/// `ADEN` with `ADPS = 7`, the `/128` conversion clock prescaler.
const ADCSRA_CONFIG: u8 = 0x80 | 0x07;

/// The start-conversion bit in `ADCSRA`.
const ADSC: u8 = 0x40;

/// The `AVcc` reference selection in `ADMUX`.
const REFS_AVCC: u8 = 0x40;

/// Returns the ADC register addresses.
#[inline]
const fn regs() -> Adc {
    mcu::adc()
}

/// Maps a board pin number to its ADC channel.
#[must_use]
pub const fn map(number: u8) -> Option<u8> {
    mcu::adc_channel(number)
}

/// Reads a volatile byte register.
#[inline]
unsafe fn read_byte(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
#[inline]
unsafe fn write_byte(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Applies `f` to a volatile byte register.
#[inline]
fn update(address: u16, f: impl FnOnce(u8) -> u8) {
    // SAFETY: the register belongs to the fixed ADC block.
    unsafe { write_byte(address, f(read_byte(address))) };
}

/// Enables the converter with the `AVcc` reference and the `/128` clock.
#[inline]
pub fn init() {
    let adc = regs();
    // SAFETY: `ADCSRA` is a valid MMIO register. Writing the full byte enables
    // the converter, clears the start bit and leaves auto-trigger and the
    // interrupt disabled.
    unsafe { write_byte(adc.adcsra, ADCSRA_CONFIG) };
}

/// Selects a raw ADC channel and disables its digital input buffer.
///
/// Only the channel bits are used, so callers should pass a value returned by
/// [`map`].
#[inline]
pub fn select(channel: u8) {
    let adc = regs();

    let mux = match adc.kind {
        AdcKind::Classic | AdcKind::Mega => channel & 0x07,
        AdcKind::Usb => channel & 0x1F,
    };

    // SAFETY: `ADMUX` is a valid MMIO register. `REFS` selects `AVcc` and
    // `ADLAR` stays clear for a right-adjusted result.
    unsafe { write_byte(adc.admux, REFS_AVCC | mux) };

    let high_channel = channel >= 8;

    if adc.kind == AdcKind::Mega {
        // `MUX5` sits in bit 3 of `ADCSRB`.
        update(adc.adcsrb, |bits| {
            (bits & !0x08) | (u8::from(high_channel) << 3)
        });
    } else if adc.kind == AdcKind::Usb {
        // The five-bit `MUX` already covers every single-ended channel.
        update(adc.adcsrb, |bits| bits & !0x20);
    }

    if high_channel {
        if adc.didr1 != 0 {
            update(adc.didr1, |bits| bits | (1 << (channel - 8)));
        }
    } else {
        update(adc.didr0, |bits| bits | (1 << (channel & 0x07)));
    }
}

/// Powers the converter down.
#[inline]
pub fn disable() {
    let adc = regs();
    // SAFETY: `ADCSRA` is a valid MMIO register; clearing `ADEN` stops the
    // converter and leaves the prescaler at its reset value.
    unsafe { write_byte(adc.adcsra, 0) };
}

/// Starts one conversion without waiting for the result.
///
/// The caller must poll [`ready`] before reading the data register with
/// [`read_now`]. Starting a conversion while one is already running has no
/// effect on the in-flight conversion.
#[inline]
pub fn start() {
    let adc = regs();
    // SAFETY: `ADCSRA` is a valid MMIO register; only the start bit is set.
    update(adc.adcsra, |bits| bits | ADSC);
}

/// Returns `true` when no conversion is in progress.
#[inline]
#[must_use]
pub fn ready() -> bool {
    let adc = regs();
    // SAFETY: `ADCSRA` is a valid MMIO register.
    unsafe { read_byte(adc.adcsra) & ADSC == 0 }
}

/// Reads the last conversion result.
///
/// Reading the 16-bit data register in one operation also releases the lock on
/// `ADCL`. Call only after [`ready`] returned `true`.
#[inline]
#[must_use]
pub fn read_now() -> u16 {
    let adc = regs();
    // SAFETY: `adc.data` is the fixed 16-bit result register.
    unsafe { core::ptr::read_volatile(adc.data as *const u16) }
}

/// Starts one conversion and returns its right-adjusted 10-bit result.
///
/// The call waits until the hardware clears the start bit, so it does not time
/// out. It is not reentrant: do not call it from an interrupt handler while the
/// main program may also be converting.
#[must_use]
#[inline]
pub fn read() -> u16 {
    start();

    while !ready() {
        core::hint::spin_loop();
    }

    read_now()
}
