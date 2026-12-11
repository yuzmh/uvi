//! Minimal AVR hardware abstraction layer for una.
//!
//! Every driver in this crate talks directly to the registers described by the
//! selected `avr-device` PAC. Module availability is controlled by Cargo
//! features and by the selected MCU.

#![no_std]
#![cfg_attr(feature = "timer", feature(abi_avr_interrupt))]
#![feature(asm_experimental_arch)]
#![warn(missing_docs)]

#[cfg(not(target_arch = "avr"))]
compile_error!("una-hal only supports the `avr-none` target");

#[cfg(not(any(feature = "atmega328p", feature = "atmega2560")))]
compile_error!("select exactly one MCU feature: `atmega328p` or `atmega2560`");

#[cfg(all(feature = "atmega328p", feature = "atmega2560"))]
compile_error!("`atmega328p` and `atmega2560` are mutually exclusive");

pub mod clock;
pub mod interrupts;
pub mod pac;

#[cfg(feature = "gpio")]
pub mod gpio;

#[cfg(feature = "delay")]
pub mod delay;

#[cfg(feature = "timer")]
pub mod time;

#[cfg(feature = "uart")]
pub mod uart;

#[cfg(feature = "spi")]
pub mod spi;

#[cfg(feature = "i2c")]
pub mod i2c;

#[cfg(feature = "adc")]
pub mod adc;

#[cfg(feature = "pwm")]
pub mod pwm;

#[cfg(feature = "eeprom")]
pub mod eeprom;

#[cfg(feature = "watchdog")]
pub mod watchdog;

#[cfg(feature = "power")]
pub mod power;

pub use clock::Clock;
pub use pac::device;

#[cfg(feature = "gpio")]
pub use gpio::{Mode, Pin};

#[cfg(feature = "delay")]
pub use delay::delay;

#[cfg(feature = "timer")]
pub use time::{HwTimer, Instant, Timer};

#[cfg(feature = "uart")]
pub use uart::Uart;

#[cfg(feature = "spi")]
pub use spi::{Spi, SpiMode, SpiPins};

#[cfg(feature = "i2c")]
pub use i2c::I2c;

#[cfg(feature = "adc")]
pub use adc::Adc;

#[cfg(feature = "pwm")]
pub use pwm::Pwm;

#[cfg(feature = "eeprom")]
pub use eeprom::Eeprom;

#[cfg(feature = "watchdog")]
pub use watchdog::Watchdog;

#[cfg(feature = "power")]
pub use power::{Peripheral, Power, SleepMode};
