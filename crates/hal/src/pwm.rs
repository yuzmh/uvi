//! Raw timer/counter PWM register operations.
//!
//! Every compare channel belongs to a fixed timer, and all channels of one
//! timer share a single time base. [`configure`] programs that time base,
//! [`set_duty`] writes one compare value and [`set_com`] connects or
//! disconnects one output.
//!
//! Timers with a fixed period run in phase-correct PWM with `TOP` 255. Wide
//! timers use fast PWM mode 14, where `ICR` holds `TOP`. On the USB AVRs,
//! Timer4 is a 10-bit high-speed timer with a fixed `TOP` of 1023 and separate
//! `PWM4x` output-enable bits. Prescaler selection, `TOP` calculation and duty
//! conversion are the caller's job; this module only writes the resulting
//! register values.

use crate::irq;
use crate::mcu::{self, Timer};

#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
use crate::pwm4;

/// Maps a board pin number to its timer and compare channel.
///
/// The channel index is 0 for `A`, 1 for `B` and 2 for `C`.
#[must_use]
pub const fn map(number: u8) -> Option<(u8, u8)> {
    mcu::pwm(number)
}

/// Returns `true` for a 16-bit timer.
#[must_use]
pub fn is_wide(timer: u8) -> bool {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        return false;
    }

    mcu::timer(timer).is_some_and(|timer| timer.wide)
}

/// Returns the fixed `TOP` and output period of a timer without a `TOP`
/// register.
///
/// The period is the number of timer clocks in one output cycle, so the PWM
/// frequency is `CPU_HZ / (prescaler * period)`. Timers that use `ICR` or
/// `OCR` as `TOP` return `None`.
#[must_use]
pub fn fixed_timing(timer: u8) -> Option<(u16, u32)> {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        return Some((1023, 1024));
    }

    mcu::timer(timer).and_then(|timer| timer.fixed)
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

/// Applies `f` to a volatile byte register.
#[inline]
fn update(register: u16, f: impl FnOnce(u8) -> u8) {
    // SAFETY: the register belongs to a fixed timer block.
    unsafe { write(register, f(read(register))) };
}

/// Returns the compare register address of `channel`.
#[inline]
fn compare(regs: Timer, channel: u8) -> Option<u16> {
    match regs.compare.get(usize::from(channel)) {
        Some(&address) if address != 0 => Some(address),
        _ => None,
    }
}

/// Programs the waveform mode, `TOP` and clock select of `timer`.
///
/// `clock_select` is masked to the three `CS` bits, so the mode bits stay
/// intact. On a timer with a fixed `TOP` the `top` argument is ignored.
/// Unknown timers are ignored.
#[inline]
pub fn configure(timer: u8, clock_select: u8, top: u16) {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        pwm4::configure(clock_select);
        return;
    }

    let Some(regs) = mcu::timer(timer) else {
        return;
    };

    let clock = clock_select & 0b111;

    irq::free(|| {
        update(regs.control_a, |bits| {
            (bits & 0b1111_1100) | if regs.wide { 0b10 } else { 0b01 }
        });

        if regs.wide {
            update(regs.control_b, |bits| {
                (bits & 0b1110_0000) | 0b0001_1000 | clock
            });

            // SAFETY: `top` is the valid 16-bit `TOP` register of this timer
            // and interrupts are disabled, so both byte accesses stay together.
            unsafe { core::ptr::write_volatile(regs.top as *mut u16, top) };
        } else {
            update(regs.control_b, |bits| (bits & 0b1111_0111) | clock);
        }
    });
}

/// Returns the compare register of `timer`/`channel`.
///
/// Returns `None` for an unknown timer or channel, or for the USB Timer4,
/// whose compare registers are written through a shared high-byte latch.
#[must_use]
pub fn compare_register(timer: u8, channel: u8) -> Option<u16> {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        return None;
    }

    let regs = mcu::timer(timer)?;
    let address = match channel {
        0 => regs.compare[0],
        1 => regs.compare[1],
        2 => regs.compare[2],
        _ => 0,
    };

    if address == 0 { None } else { Some(address) }
}

/// Writes a duty value to a cached compare register.
///
/// `register` must come from [`compare_register`]. `wide` selects the 16-bit
/// write path.
#[inline]
pub fn set_duty_at(register: u16, wide: bool, value: u16) {
    if wide {
        irq::free(|| {
            // SAFETY: the register was validated by `compare_register` and
            // interrupts are disabled so both byte accesses stay together.
            unsafe { core::ptr::write_volatile(register as *mut u16, value) };
        });
    } else {
        // SAFETY: `register` is a valid 8-bit compare register.
        unsafe { write(register, value.to_le_bytes()[0]) };
    }
}

/// Writes one compare channel's duty value.
///
/// Values above 255 are truncated to their low byte on an 8-bit timer. Unknown
/// timers and channels are ignored.
#[inline]
pub fn set_duty(timer: u8, channel: u8, value: u16) {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        pwm4::set_duty(channel, value);
        return;
    }

    let Some(regs) = mcu::timer(timer) else {
        return;
    };
    let Some(register) = compare(regs, channel) else {
        return;
    };

    if regs.wide {
        irq::free(|| {
            // SAFETY: `register` is the valid 16-bit compare register of this
            // channel and interrupts are disabled, so both byte accesses stay
            // together.
            unsafe { core::ptr::write_volatile(register as *mut u16, value) };
        });
    } else {
        // SAFETY: `register` is the valid 8-bit compare register of this
        // channel.
        unsafe { write(register, value.to_le_bytes()[0]) };
    }
}

/// Connects or disconnects one compare output.
///
/// Connecting selects the non-inverting compare mode. Unknown timers and
/// channels are ignored.
#[inline]
pub fn set_com(timer: u8, channel: u8, enabled: bool) {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        pwm4::set_com(channel, enabled);
        return;
    }

    if channel > 2 {
        return;
    }

    let Some(regs) = mcu::timer(timer) else {
        return;
    };

    if compare(regs, channel).is_none() {
        return;
    }

    let shift = 6 - 2 * channel;
    let mask = 0b11 << shift;
    let value = if enabled { 0b10 << shift } else { 0 };

    irq::free(|| update(regs.control_a, |bits| (bits & !mask) | value));
}

/// Disconnects the clock and leaves the waveform mode untouched.
///
/// Unknown timers are ignored.
#[inline]
pub fn stop(timer: u8) {
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    if timer == 4 {
        pwm4::stop();
        return;
    }

    let Some(regs) = mcu::timer(timer) else {
        return;
    };

    let mask = if regs.wide { 0b1110_0000 } else { 0b1111_1000 };

    irq::free(|| update(regs.control_b, |bits| bits & mask));
}
