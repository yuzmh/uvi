//! The register definitions for the selected MCU.
//!
//! The selected `avr-device` device module is re-exported unchanged. Drivers in
//! this crate use the PAC's register blocks and pointer constants directly, so
//! all register metadata stays at compile time.

#[cfg(all(feature = "atmega328p", not(feature = "atmega2560")))]
pub use avr_device::atmega328p as device;

#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
pub use avr_device::atmega2560 as device;
