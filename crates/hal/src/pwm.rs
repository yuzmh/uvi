//! Raw timer/counter PWM register operations.
//!
//! Every compare channel belongs to a fixed timer, and all channels of one
//! timer share a single time base. [`configure`] programs that time base,
//! [`set_duty`] writes one compare value and [`set_com`] connects or
//! disconnects one output.
//!
//! Timers 0 and 2 are 8-bit and use phase-correct PWM with a fixed `TOP` of
//! 255. Timers 1, 3, 4 and 5 are 16-bit and use fast PWM mode 14, where `ICR`
//! holds `TOP`. On the `ATmega32U4`, Timer4 is a 10-bit high-speed timer with
//! a fixed `TOP` of 1023 and separate `PWM4x` output-enable bits. Prescaler
//! selection, `TOP` calculation and duty conversion are the caller's job; this
//! module only writes the resulting register values.

use crate::irq;
use crate::pac::device::{TC0, TC1};

#[cfg(any(feature = "atmega328p", feature = "atmega2560"))]
use crate::pac::device::TC2;

#[cfg(feature = "atmega32u4")]
use crate::pac::device::TC3;

#[cfg(feature = "atmega32u4")]
use crate::pwm4;

#[cfg(feature = "atmega2560")]
use crate::pac::device::{TC3, TC4, TC5};

/// Maps an Arduino-style pin number to its timer and compare channel.
///
/// The channel index is 0 for `A`, 1 for `B` and 2 for `C`.
#[must_use]
#[cfg(feature = "atmega328p")]
pub const fn map(number: u8) -> Option<(u8, u8)> {
    match number {
        3 => Some((2, 1)),
        5 => Some((0, 1)),
        6 => Some((0, 0)),
        9 => Some((1, 0)),
        10 => Some((1, 1)),
        11 => Some((2, 0)),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its timer and compare channel.
///
/// The channel index is 0 for `A`, 1 for `B`, 2 for `C` and 3 for `D`.
#[must_use]
#[cfg(feature = "atmega32u4")]
pub const fn map(number: u8) -> Option<(u8, u8)> {
    match number {
        3 => Some((0, 1)),
        5 => Some((3, 0)),
        6 => Some((4, 3)),
        9 => Some((1, 0)),
        10 => Some((1, 1)),
        11 => Some((0, 0)),
        13 => Some((4, 0)),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its timer and compare channel.
///
/// The channel index is 0 for `A`, 1 for `B` and 2 for `C`.
#[must_use]
#[cfg(feature = "atmega2560")]
pub const fn map(number: u8) -> Option<(u8, u8)> {
    match number {
        2 => Some((3, 1)),
        3 => Some((3, 2)),
        4 => Some((0, 1)),
        5 => Some((3, 0)),
        6 => Some((4, 0)),
        7 => Some((4, 1)),
        8 => Some((4, 2)),
        9 => Some((2, 1)),
        10 => Some((2, 0)),
        11 => Some((1, 0)),
        12 => Some((1, 1)),
        13 => Some((0, 0)),
        44 => Some((5, 2)),
        45 => Some((5, 1)),
        46 => Some((5, 0)),
        _ => None,
    }
}

/// Returns `true` for a 16-bit timer.
#[must_use]
#[inline]
pub const fn is_wide(timer: u8) -> bool {
    #[cfg(feature = "atmega32u4")]
    {
        matches!(timer, 1 | 3)
    }

    #[cfg(not(feature = "atmega32u4"))]
    {
        matches!(timer, 1 | 3 | 4 | 5)
    }
}

/// Returns the fixed `TOP` and output period of a timer without a `TOP`
/// register.
///
/// The period is the number of timer clocks in one output cycle, so the PWM
/// frequency is `CPU_HZ / (prescaler * period)`. Timers that use `ICR` or
/// `OCR` as `TOP` return `None`.
#[must_use]
#[inline]
pub const fn fixed_timing(timer: u8) -> Option<(u16, u32)> {
    #[cfg(feature = "atmega32u4")]
    {
        match timer {
            0 => Some((255, 512)),
            4 => Some((1023, 1024)),
            _ => None,
        }
    }

    #[cfg(not(feature = "atmega32u4"))]
    {
        match timer {
            0 | 2 => Some((255, 512)),
            _ => None,
        }
    }
}

/// Type-erased addresses of one timer's PWM registers.
#[derive(Clone, Copy)]
struct Regs {
    /// `TCCRxA`, which holds the waveform and compare-output bits.
    control_a: *mut u8,
    /// `TCCRxB`, which holds the waveform and clock-select bits.
    control_b: *mut u8,
    /// `OCRxA`, `OCRxB` and `OCRxC`; unused entries are null.
    compare: [*mut u8; 3],
    /// `ICRx`, the `TOP` register of a 16-bit timer.
    icr: *mut u8,
}

/// Returns the data-space address of a register.
#[inline]
const fn addr<T>(reg: &T) -> *mut u8 {
    core::ptr::from_ref(reg).cast_mut().cast::<u8>()
}

#[rustfmt::skip]
macro_rules! timer8 {
    ($tc:ty, $a:ident, $b:ident, $oa:ident, $ob:ident) => {{
        // SAFETY: `<$tc>::ptr()` is the fixed data-space address of the timer.
        let r = unsafe { &*<$tc>::ptr() };
        Regs {
            control_a: addr(r.$a()),
            control_b: addr(r.$b()),
            compare: [addr(r.$oa()), addr(r.$ob()), core::ptr::null_mut()],
            icr: core::ptr::null_mut(),
        }
    }};
}

#[rustfmt::skip]
macro_rules! timer16 {
    ($tc:ty, $a:ident, $b:ident, $icr:ident, [$($ocr:ident),+]) => {{
        // SAFETY: `<$tc>::ptr()` is the fixed data-space address of the timer.
        let r = unsafe { &*<$tc>::ptr() };
        let mut compare = [core::ptr::null_mut(); 3];
        let mut index = 0;
        $(compare[index] = addr(r.$ocr()); index += 1;)+
        Regs { control_a: addr(r.$a()), control_b: addr(r.$b()), compare, icr: addr(r.$icr()) }
    }};
}

/// Returns the register addresses of `timer`, or `None` for an unknown timer.
#[inline]
const fn timer_regs(timer: u8) -> Option<Regs> {
    #[cfg(feature = "atmega328p")]
    let regs = match timer {
        0 => Some(timer8!(TC0, tccr0a, tccr0b, ocr0a, ocr0b)),
        1 => Some(timer16!(TC1, tccr1a, tccr1b, icr1, [ocr1a, ocr1b])),
        2 => Some(timer8!(TC2, tccr2a, tccr2b, ocr2a, ocr2b)),
        _ => None,
    };

    #[cfg(feature = "atmega32u4")]
    let regs = match timer {
        0 => Some(timer8!(TC0, tccr0a, tccr0b, ocr0a, ocr0b)),
        1 => Some(timer16!(TC1, tccr1a, tccr1b, icr1, [ocr1a, ocr1b, ocr1c])),
        3 => Some(timer16!(TC3, tccr3a, tccr3b, icr3, [ocr3a, ocr3b, ocr3c])),
        _ => None,
    };

    #[cfg(feature = "atmega2560")]
    let regs = match timer {
        0 => Some(timer8!(TC0, tccr0a, tccr0b, ocr0a, ocr0b)),
        1 => Some(timer16!(TC1, tccr1a, tccr1b, icr1, [ocr1a, ocr1b])),
        2 => Some(timer8!(TC2, tccr2a, tccr2b, ocr2a, ocr2b)),
        3 => Some(timer16!(TC3, tccr3a, tccr3b, icr3, [ocr3a, ocr3b, ocr3c])),
        4 => Some(timer16!(TC4, tccr4a, tccr4b, icr4, [ocr4a, ocr4b, ocr4c])),
        5 => Some(timer16!(TC5, tccr5a, tccr5b, icr5, [ocr5a, ocr5b, ocr5c])),
        _ => None,
    };

    regs
}

/// Returns the compare register address of `channel`.
#[inline]
fn compare(regs: Regs, channel: u8) -> Option<*mut u8> {
    let register = *regs.compare.get(usize::from(channel))?;

    if register.is_null() {
        None
    } else {
        Some(register)
    }
}

/// Applies `f` to a volatile byte register.
#[inline]
fn update(register: *mut u8, f: impl FnOnce(u8) -> u8) {
    // SAFETY: `register` is a valid MMIO byte provided by `timer_regs`.
    unsafe {
        let bits = core::ptr::read_volatile(register);
        core::ptr::write_volatile(register, f(bits));
    }
}

/// Programs the waveform mode, `TOP` and clock select of `timer`.
///
/// `clock_select` is masked to the three `CS` bits, so the mode bits stay
/// intact. On an 8-bit timer `top` is ignored because `TOP` is fixed at 255.
/// Unknown timers are ignored.
#[inline]
pub fn configure(timer: u8, clock_select: u8, top: u16) {
    #[cfg(feature = "atmega32u4")]
    if timer == 4 {
        pwm4::configure(clock_select);
        return;
    }

    let Some(regs) = timer_regs(timer) else {
        return;
    };

    let wide = is_wide(timer);
    let clock = clock_select & 0b111;

    irq::free(|| {
        update(regs.control_a, |bits| {
            (bits & 0b1111_1100) | if wide { 0b10 } else { 0b01 }
        });

        if wide {
            update(regs.control_b, |bits| {
                (bits & 0b1110_0000) | 0b0001_1000 | clock
            });

            // SAFETY: `icr` is the valid 16-bit `TOP` register of this timer
            // and interrupts are disabled, so both byte accesses stay together.
            unsafe { core::ptr::write_volatile(regs.icr.cast::<u16>(), top) };
        } else {
            update(regs.control_b, |bits| (bits & 0b1111_0111) | clock);
        }
    });
}

/// Writes one compare channel's duty value.
///
/// Values above 255 are truncated to their low byte on an 8-bit timer. Unknown
/// timers and channels are ignored.
#[inline]
pub fn set_duty(timer: u8, channel: u8, value: u16) {
    #[cfg(feature = "atmega32u4")]
    if timer == 4 {
        pwm4::set_duty(channel, value);
        return;
    }

    let Some(regs) = timer_regs(timer) else {
        return;
    };
    let Some(register) = compare(regs, channel) else {
        return;
    };

    if is_wide(timer) {
        irq::free(|| {
            // SAFETY: `register` is the valid 16-bit compare register of this
            // channel and interrupts are disabled, so both byte accesses stay
            // together.
            unsafe { core::ptr::write_volatile(register.cast::<u16>(), value) };
        });
    } else {
        // SAFETY: `register` is the valid 8-bit compare register of this
        // channel.
        unsafe { core::ptr::write_volatile(register, value.to_le_bytes()[0]) };
    }
}

/// Connects or disconnects one compare output.
///
/// Connecting selects the non-inverting compare mode. Unknown timers and
/// channels are ignored.
#[inline]
pub fn set_com(timer: u8, channel: u8, enabled: bool) {
    #[cfg(feature = "atmega32u4")]
    if timer == 4 {
        pwm4::set_com(channel, enabled);
        return;
    }

    if channel > 2 {
        return;
    }

    let Some(regs) = timer_regs(timer) else {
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
    #[cfg(feature = "atmega32u4")]
    if timer == 4 {
        pwm4::stop();
        return;
    }

    let Some(regs) = timer_regs(timer) else {
        return;
    };

    let mask = if is_wide(timer) {
        0b1110_0000
    } else {
        0b1111_1000
    };

    irq::free(|| update(regs.control_b, |bits| bits & mask));
}
