//! Timer4 PWM helpers for the `ATmega32U4`.
//!
//! Timer4 is a 10-bit high-speed timer with a fixed `TOP` of `0x3FF` in fast
//! PWM mode. Its compare values are written through the shared `TC4H` latch,
//! and each output has a separate `PWM4x` enable bit.

use crate::irq;
use crate::pac::device::{TC4, tc4};

/// Returns the Timer4 register block.
#[inline]
const fn timer4() -> &'static tc4::RegisterBlock {
    // SAFETY: TC4::ptr is a fixed, valid MMIO address.
    unsafe { &*TC4::ptr() }
}

/// Returns the data-space address of a register.
#[inline]
const fn addr<T>(reg: &T) -> *mut u8 {
    core::ptr::from_ref(reg).cast_mut().cast::<u8>()
}

/// Applies `f` to a volatile byte register.
#[inline]
fn update(register: *mut u8, f: impl FnOnce(u8) -> u8) {
    // SAFETY: `register` is a valid MMIO byte provided by this module.
    unsafe {
        let bits = core::ptr::read_volatile(register);
        core::ptr::write_volatile(register, f(bits));
    }
}

/// Programs Timer4 as a 10-bit fast PWM timer with a fixed `TOP` of `0x3FF`.
///
/// `clock_select` uses the same divider codes as the other timers (1, 2, 3, 4
/// and 5 for 1, 8, 64, 256 and 1024), translated to the four-bit `CS4` field.
#[inline]
pub fn configure(clock_select: u8) {
    let regs = timer4();
    let cs4 = match clock_select {
        1 => 1,
        2 => 4,
        3 => 7,
        4 => 9,
        5 => 11,
        _ => 0,
    };

    irq::free(|| {
        // SAFETY: all four registers belong to Timer4. Zero selects fast PWM
        // with `TOP = 0x3FF`, disconnects both PWM outputs, and the CS4 write
        // starts the timer with the requested prescaler.
        unsafe {
            regs.tccr4a().write(|w| w.bits(0));
            regs.tccr4c().write(|w| w.bits(0));
            regs.tccr4d().write(|w| w.bits(0));
            regs.tccr4b().write(|w| w.bits(cs4));
        }
    });
}

/// Writes one 10-bit compare value through the shared `TC4H` latch.
#[inline]
pub fn set_duty(channel: u8, value: u16) {
    let regs = timer4();

    let register = match channel {
        0 => addr(regs.ocr4a()),
        1 => addr(regs.ocr4b()),
        3 => addr(regs.ocr4d()),
        _ => return,
    };

    let high_register = addr(regs.tc4h());
    let [low, high] = value.to_le_bytes();
    let high = high & 0x03;

    irq::free(|| {
        // SAFETY: `TC4H` is the shared high-byte latch of Timer4 and
        // `register` is one of its compare registers. Interrupts are disabled
        // so the two writes cannot be separated.
        unsafe {
            core::ptr::write_volatile(high_register, high);
            core::ptr::write_volatile(register, low);
        }
    });
}

/// Connects or disconnects one Timer4 PWM output.
///
/// Timer4 uses separate `PWM4x` enable bits in `TCCR4A`/`TCCR4C`; the compare
/// mode is always non-inverting.
#[inline]
pub fn set_com(channel: u8, enabled: bool) {
    let regs = timer4();

    let (control, shift, enable_bit) = match channel {
        0 => (addr(regs.tccr4a()), 6u8, 1u8),
        1 => (addr(regs.tccr4a()), 4, 0),
        3 => (addr(regs.tccr4c()), 2, 0),
        _ => return,
    };

    let mask = (0b11u8 << shift) | (1u8 << enable_bit);
    let value = if enabled {
        (0b10u8 << shift) | (1u8 << enable_bit)
    } else {
        0
    };

    irq::free(|| update(control, |bits| (bits & !mask) | value));
}

/// Clears the Timer4 clock-select field.
#[inline]
pub fn stop() {
    irq::free(|| update(addr(timer4().tccr4b()), |bits| bits & 0xF0));
}
