//! Register definitions for the selected MCU.
//!
//! The selected `avr-device` device module is re-exported unchanged. The
//! low-level modules use its register blocks and pointer constants directly,
//! so all register metadata stays at compile time.

#[cfg(feature = "atmega328p")]
pub use avr_device::atmega328p as device;

#[cfg(all(
    feature = "atmega32u4",
    not(feature = "atmega328p"),
    not(feature = "atmega2560")
))]
pub use avr_device::atmega32u4 as device;

#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
pub use avr_device::atmega2560 as device;
