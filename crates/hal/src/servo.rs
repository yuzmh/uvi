//! Raw Timer1 operations for the servo pulse generator.
//!
//! The timer runs in CTC mode with a 20 ms period. Compare match A starts a
//! frame, compare match B ends the pulse of the current channel and schedules
//! the next one. The high-level bank in `uvi-core` owns the channel table and
//! the interrupt entry points.

use crate::irq;
use crate::mcu;

/// `OCIE1A`: frame-start interrupt enable.
const OCIE1A: u8 = 1 << 1;

/// `OCIE1B`: pulse-end interrupt enable.
const OCIE1B: u8 = 1 << 2;

/// `WGM12`: CTC mode with `OCR1A` as `TOP`.
const WGM12: u8 = 1 << 3;

/// `CS` value for a divide-by-8 prescaler.
const CS_DIV8: u8 = 0b010;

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

/// Writes a volatile 16-bit register.
#[inline]
unsafe fn write_word(address: u16, value: u16) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u16, value) }
}

/// Configures Timer1 in CTC mode and starts the frame interrupt.
///
/// `top` is the `OCR1A` value; the frame period is `top + 1` timer clocks. The
/// pulse interrupt stays disabled until [`enable_pulse`] is called.
#[inline]
#[must_use]
pub fn configure(top: u16) -> bool {
    let Some(timer) = mcu::timer(1) else {
        return false;
    };

    if !timer.wide {
        return false;
    }

    irq::free(|| {
        // SAFETY: Timer1 registers are valid and volatile. The sequence stops
        // the clock, selects CTC mode, and only then connects the prescaler.
        unsafe {
            write(timer.control_a, 0);
            write(timer.control_b, 0);
            write_word(timer.counter, 0);
            write_word(timer.compare[0], top);

            let mask = read(mcu::timer1_mask());
            write(mcu::timer1_mask(), (mask | OCIE1A) & !OCIE1B);
            write(timer.control_b, WGM12 | CS_DIV8);
        }
    });

    true
}

/// Enables or disables the frame-start interrupt.
#[inline]
pub fn enable_frame(enabled: bool) {
    set_mask(OCIE1A, enabled);
}

/// Enables or disables the pulse-end interrupt.
#[inline]
pub fn enable_pulse(enabled: bool) {
    set_mask(OCIE1B, enabled);
}

/// Writes the frame period compare value (`OCR1A`).
#[inline]
pub fn set_frame_compare(value: u16) {
    if let Some(timer) = mcu::timer(1) {
        irq::free(|| {
            // SAFETY: OCR1A is a valid Timer1 register.
            unsafe { write_word(timer.compare[0], value) };
        });
    }
}

/// Writes the pulse-end compare value (`OCR1B`).
#[inline]
pub fn set_pulse_compare(value: u16) {
    if let Some(timer) = mcu::timer(1) {
        // SAFETY: OCR1B is a valid Timer1 register and the servo interrupt is
        // the only writer while the bank is active.
        unsafe { write_word(timer.compare[1], value) };
    }
}

/// Stops the timer and disables both interrupts.
#[inline]
pub fn stop() {
    let Some(timer) = mcu::timer(1) else {
        return;
    };

    irq::free(|| {
        // SAFETY: Timer1 registers are valid and volatile.
        unsafe {
            write(timer.control_b, 0);
            write_word(timer.counter, 0);

            let mask = read(mcu::timer1_mask());
            write(mcu::timer1_mask(), mask & !(OCIE1A | OCIE1B));
        }
    });
}

/// Sets or clears one interrupt-enable bit in `TIMSK1`.
#[inline]
fn set_mask(bit: u8, enabled: bool) {
    irq::free(|| {
        // SAFETY: TIMSK1 is a valid register of the selected MCU.
        unsafe {
            let address = mcu::timer1_mask();
            let mask = read(address);

            if enabled {
                write(address, mask | bit);
            } else {
                write(address, mask & !bit);
            }
        }
    });
}
