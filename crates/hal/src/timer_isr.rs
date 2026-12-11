//! Timer0 millisecond interrupt.
//!
//! Keeping the entry point in its own codegen unit means the vector and its
//! prologue are pulled in only when the `timer` feature references it.

use crate::timer::tick;

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega328p")]
#[unsafe(export_name = "__vector_14")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega328pb")]
#[unsafe(export_name = "__vector_14")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega2560")]
#[unsafe(export_name = "__vector_21")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
#[unsafe(export_name = "__vector_21")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega32u2")]
#[unsafe(export_name = "__vector_19")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "atmega1284p")]
#[unsafe(export_name = "__vector_16")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "attiny85")]
#[unsafe(export_name = "__vector_10")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "attiny84")]
#[unsafe(export_name = "__vector_9")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}

/// Timer0 compare-match A interrupt.
#[cfg(feature = "attiny88")]
#[unsafe(export_name = "__vector_12")]
pub extern "avr-interrupt" fn timer0_compare_a() {
    tick();
}
