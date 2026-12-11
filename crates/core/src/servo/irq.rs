//! Timer1 compare interrupts for the servo bank.
//!
//! The pair of handlers is emitted for the selected MCU only. They live in
//! their own module so the vector code is linked when [`crate::servo`] is used.

/// Declares the frame-start and pulse-end handlers of one MCU.
macro_rules! servoirqs {
    ($frame:literal, $pulse:literal) => {
        #[unsafe(export_name = $frame)]
        pub extern "avr-interrupt" fn frame() {
            crate::servo::bank::frame_tick();
        }

        #[unsafe(export_name = $pulse)]
        pub extern "avr-interrupt" fn pulse() {
            crate::servo::bank::pulse_tick();
        }
    };
}

#[cfg(feature = "atmega328p")]
servoirqs!("__vector_11", "__vector_12");

#[cfg(feature = "atmega328pb")]
servoirqs!("__vector_11", "__vector_12");

#[cfg(feature = "atmega2560")]
servoirqs!("__vector_17", "__vector_18");

#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
servoirqs!("__vector_17", "__vector_18");

#[cfg(feature = "atmega32u2")]
servoirqs!("__vector_15", "__vector_16");

#[cfg(feature = "atmega1284p")]
servoirqs!("__vector_13", "__vector_14");

#[cfg(feature = "attiny84")]
servoirqs!("__vector_6", "__vector_7");

#[cfg(feature = "attiny88")]
servoirqs!("__vector_9", "__vector_10");
