//! Raw Timer0 millisecond source and Timer1 counter operations.

use crate::clock::CPU_HZ;
use crate::irq;
use crate::pac::device::{TC0, TC1, tc0, tc1};

/// CPU ticks in one millisecond.
const TICKS_PER_MS: u32 = CPU_HZ / 1_000;

/// Prescaler for the 1 ms time base.
const PRESCALER: u32 = if TICKS_PER_MS / 64 <= 256 { 64 } else { 256 };

/// Compare value for a 1 ms tick.
const COMPARE: u8 = {
    let value = (TICKS_PER_MS / PRESCALER).saturating_sub(1);

    if value > u8::MAX as u32 {
        u8::MAX
    } else {
        value.to_le_bytes()[0]
    }
};

/// `CS` value for prescaler 64.
const CS_64: u8 = 0b011;

/// `CS` value for prescaler 256.
const CS_256: u8 = 0b100;

/// `TCCR0B` clock-select value.
const CLOCK_SELECT: u8 = if PRESCALER == 64 { CS_64 } else { CS_256 };

/// `WGM01`, CTC mode.
const WGM_CTC: u8 = 0b10;

/// `OCIE0A`.
const OCIE0A: u8 = 1 << 1;

/// Timer1 prescalers.
const PRESCALERS: [u16; 5] = [1, 8, 64, 256, 1024];

/// Timer1 clock-select values.
const CLOCK_SELECTS: [u8; 5] = [0b001, 0b010, 0b011, 0b100, 0b101];

/// Wrapping millisecond counter.
static mut MILLIS: u32 = 0;

/// Set once Timer0 has been configured.
static mut READY: bool = false;

/// Keeps the Timer0 interrupt entry point alive through LTO.
#[used]
static KEEP_ISR: extern "avr-interrupt" fn() = timer0_compare_a;

/// Configures Timer0 once and leaves it running.
pub fn init() {
    let _ = KEEP_ISR;

    irq::free(|| {
        // SAFETY: READY is only accessed with interrupts disabled.
        if unsafe { READY } {
            return;
        }

        let tc0 = timer0();

        // SAFETY: Timer0 registers are valid and volatile. The sequence
        // selects CTC mode, a prescaled clock, and compare-match A interrupts.
        unsafe {
            tc0.tccr0b().write(|w| w.bits(0));
            tc0.tccr0a().write(|w| w.bits(WGM_CTC));
            tc0.tcnt0().write(|w| w.bits(0));
            tc0.ocr0a().write(|w| w.bits(COMPARE));
            tc0.timsk0().modify(|r, w| w.bits(r.bits() | OCIE0A));
            tc0.tccr0b().write(|w| w.bits(CLOCK_SELECT));
        }

        // SAFETY: written with interrupts disabled.
        unsafe { READY = true }
    });
}

/// Returns the wrapped millisecond counter.
#[inline]
#[must_use]
pub fn millis() -> u32 {
    init();

    irq::free(|| {
        // SAFETY: the read runs with interrupts disabled, so the ISR cannot
        // update the counter during the 32-bit load.
        unsafe { MILLIS }
    })
}

/// Resets Timer1 and stops its clock.
#[inline]
pub fn hw_new() {
    let timer = timer1();

    // SAFETY: Timer1 registers are valid and volatile. Zero selects normal
    // mode with the clock stopped.
    unsafe {
        timer.tccr1a().write(|w| w.bits(0));
        timer.tccr1b().write(|w| w.bits(0));
        timer.tcnt1().write(|w| w.bits(0));
    }
}

/// Selects the closest Timer1 prescaler for `hz`.
///
/// Returns the clock-select bits and the actual frequency.
#[inline]
#[must_use]
pub fn hw_set_freq(hz: u32) -> Option<(u8, u32)> {
    if hz == 0 || hz < CPU_HZ / 1024 {
        return None;
    }

    let mut best = 0;
    let mut best_error = u32::MAX;

    for (index, prescaler) in PRESCALERS.iter().enumerate() {
        let actual = CPU_HZ / u32::from(*prescaler);
        let error = actual.abs_diff(hz);

        if error < best_error {
            best_error = error;
            best = index;
        }
    }

    hw_stop();

    // SAFETY: normal mode, stopped clock.
    unsafe {
        let timer = timer1();
        timer.tccr1a().write(|w| w.bits(0));
        timer.tccr1b().write(|w| w.bits(0));
    }

    Some((CLOCK_SELECTS[best], CPU_HZ / u32::from(PRESCALERS[best])))
}

/// Connects the Timer1 clock.
#[inline]
pub fn hw_start(clock_select: u8) {
    // SAFETY: only the prescaler bits are written and the timer is in normal
    // mode.
    unsafe {
        timer1().tccr1b().write(|w| w.bits(clock_select));
    }
}

/// Disconnects the Timer1 clock.
#[inline]
pub fn hw_stop() {
    // SAFETY: zero stops the clock without changing the mode.
    unsafe {
        timer1().tccr1b().write(|w| w.bits(0));
    }
}

/// Resets the Timer1 counter.
#[inline]
pub fn hw_reset() {
    irq::free(|| {
        // SAFETY: TCNT1 is a valid Timer1 register.
        unsafe { timer1().tcnt1().write(|w| w.bits(0)) }
    });
}

/// Reads the Timer1 counter atomically.
#[inline]
#[must_use]
pub fn hw_count() -> u16 {
    irq::free(|| timer1().tcnt1().read().bits())
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega328p")]
#[unsafe(export_name = "__vector_14")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    // SAFETY: this is the only writer of MILLIS.
    unsafe { MILLIS = MILLIS.wrapping_add(1) }
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega32u4")]
#[unsafe(export_name = "__vector_21")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    // SAFETY: this is the only writer of MILLIS.
    unsafe { MILLIS = MILLIS.wrapping_add(1) }
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega2560")]
#[unsafe(export_name = "__vector_21")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    // SAFETY: this is the only writer of MILLIS.
    unsafe { MILLIS = MILLIS.wrapping_add(1) }
}

/// Returns the Timer0 register block.
#[inline]
const fn timer0() -> &'static tc0::RegisterBlock {
    // SAFETY: TC0::ptr is a fixed, valid MMIO address.
    unsafe { &*TC0::ptr() }
}

/// Returns the Timer1 register block.
#[inline]
const fn timer1() -> &'static tc1::RegisterBlock {
    // SAFETY: TC1::ptr is a fixed, valid MMIO address.
    unsafe { &*TC1::ptr() }
}
