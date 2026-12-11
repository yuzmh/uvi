//! Timer1 compare interrupts for the servo bank.
//!
//! The pair of handlers is emitted for the selected MCU only. They live in
//! their own module so the vector code is linked when [`crate::servo`] is used.

/// Declares the frame-start and pulse-end handlers of one MCU.
macro_rules! servo_isrs {
    ($frame:literal, $pulse:literal) => {
        #[unsafe(export_name = $frame)]
        pub extern "avr-interrupt" fn frame() {
            crate::servo_bank::frame_tick();
        }

        #[unsafe(export_name = $pulse)]
        pub extern "avr-interrupt" fn pulse() {
            crate::servo_bank::pulse_tick();
        }
    };
}

#[cfg(feature = "atmega328p")]
servo_isrs!("__vector_11", "__vector_12");

#[cfg(feature = "atmega328pb")]
servo_isrs!("__vector_11", "__vector_12");

#[cfg(feature = "atmega2560")]
servo_isrs!("__vector_11", "__vector_12");

#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
servo_isrs!("__vector_17", "__vector_18");

#[cfg(feature = "atmega32u2")]
servo_isrs!("__vector_15", "__vector_16");

#[cfg(feature = "atmega1284p")]
servo_isrs!("__vector_13", "__vector_14");

#[cfg(feature = "attiny84")]
servo_isrs!("__vector_6", "__vector_7");

#[cfg(feature = "attiny88")]
servo_isrs!("__vector_9", "__vector_10");
