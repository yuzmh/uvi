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

#[cfg(any(feature = "atmega328p", feature = "atmega32u4", feature = "atmega2560"))]
use una_hal as _;

#[cfg(all(target_arch = "avr", feature = "atmega328p", feature = "atmega32u4"))]
compile_error!("`atmega328p` and `atmega32u4` are mutually exclusive");

#[cfg(all(target_arch = "avr", feature = "atmega328p", feature = "atmega2560"))]
compile_error!("`atmega328p` and `atmega2560` are mutually exclusive");

#[cfg(all(target_arch = "avr", feature = "atmega32u4", feature = "atmega2560"))]
compile_error!("`atmega32u4` and `atmega2560` are mutually exclusive");

pub use err::{Error, Result};
pub use sched::Schedule;
pub use units::{Baud, Bytes, Current, Frequency, Percent, Power, Time, Units, Voltage};

#[cfg(all(feature = "clock", target_arch = "avr"))]
pub mod clock;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub mod gpio;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[doc(hidden)]
pub mod pins;

#[cfg(all(feature = "delay", target_arch = "avr"))]
pub mod delay;

#[cfg(all(feature = "timer", target_arch = "avr"))]
pub mod timer;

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

#[cfg(all(feature = "eeprom", target_arch = "avr"))]
pub mod eeprom;

#[cfg(all(feature = "flash", target_arch = "avr"))]
pub mod flash;

#[cfg(all(feature = "watchdog", target_arch = "avr"))]
pub mod watchdog;

#[cfg(all(feature = "power", target_arch = "avr"))]
pub mod power;
