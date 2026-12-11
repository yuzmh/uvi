//! Register definitions for the selected MCU.
//!
//! The selected `avr-device` device module is re-exported unchanged. Most
//! low-level modules use the plain addresses from [`crate::mcu`], which keeps
//! them independent of per-instance PAC accessor names; the PAC is still
//! available for register blocks with an unusual layout, such as Timer4 on the
//! USB AVRs.

#[cfg(feature = "atmega328p")]
pub use avr_device::atmega328p as device;

#[cfg(feature = "atmega328pb")]
pub use avr_device::atmega328pb as device;

#[cfg(feature = "atmega2560")]
pub use avr_device::atmega2560 as device;

#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
pub use avr_device::atmega32u4 as device;

#[cfg(feature = "atmega32u2")]
pub use avr_device::atmega32u2 as device;

#[cfg(feature = "atmega1284p")]
pub use avr_device::atmega1284p as device;

#[cfg(feature = "attiny85")]
pub use avr_device::attiny85 as device;

#[cfg(feature = "attiny84")]
pub use avr_device::attiny84 as device;

#[cfg(feature = "attiny88")]
pub use avr_device::attiny88 as device;
