//! High-level, zero-cost API for the una embedded framework.
//!
//! Pure types (units, errors, scheduling) are always available and can be
//! tested on the host. Hardware-facing modules are compiled only for a
//! supported architecture and the selected feature set; they wrap the
//! low-level register layer in `una-hal`.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

mod elec;
mod err;
mod sched;
mod unit;
pub mod units;

#[cfg(any(feature = "atmega328p", feature = "atmega2560"))]
use una_hal as _;

pub use err::{Error, Result};
pub use sched::Schedule;
pub use units::{Baud, Bytes, Current, Frequency, Percent, Power, Time, Units, Voltage};

#[cfg(all(feature = "clk", target_arch = "avr"))]
pub mod clock;

#[cfg(all(feature = "pin", target_arch = "avr"))]
pub mod pin;

#[cfg(all(feature = "dly", target_arch = "avr"))]
pub mod delay;

#[cfg(all(feature = "time", target_arch = "avr"))]
pub mod time;

#[cfg(all(feature = "uart", target_arch = "avr"))]
pub mod uart;

#[cfg(all(feature = "spi", target_arch = "avr"))]
pub mod spi;

#[cfg(all(feature = "i2c", target_arch = "avr"))]
pub mod i2c;

#[cfg(all(feature = "adc", target_arch = "avr"))]
pub mod adc;

#[cfg(all(feature = "pwm", target_arch = "avr"))]
pub mod pwm;

#[cfg(all(feature = "ee", target_arch = "avr"))]
pub mod eep;

#[cfg(all(feature = "wdt", target_arch = "avr"))]
pub mod watchdog;

#[cfg(all(feature = "pwr", target_arch = "avr"))]
pub mod power;
