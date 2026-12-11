//! A minimal, direct and fast embedded Rust framework for AVR.
//!
//! Select exactly one MCU feature and use the `avr-none` target. See the
//! workspace README for the required linker flags.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(not(any(feature = "atmega328p", feature = "atmega2560")))]
compile_error!("select exactly one MCU feature: `atmega328p` or `atmega2560`");

#[cfg(all(feature = "atmega328p", feature = "atmega2560"))]
compile_error!("`atmega328p` and `atmega2560` are mutually exclusive");

pub use una_core::{
    Baud, Bytes, Current, Error, Frequency, Percent, Power as ElectricPower, Result, Time, Units,
    Voltage,
};
pub use una_hal::clock::Clock;
pub use una_hal::interrupts;
pub use una_hal::pac::device as pac;
pub use una_macros::{irq, main, ram, setup, trap, update};

#[cfg(feature = "gpio")]
pub use una_hal::gpio::{Mode, Pin};

#[cfg(feature = "delay")]
pub use una_hal::delay::delay;

#[cfg(feature = "timer")]
pub use una_hal::time::{HwTimer, Instant, Timer};

#[cfg(feature = "uart")]
pub use una_hal::uart::Uart;

#[cfg(feature = "spi")]
pub use una_hal::spi::{Spi, SpiMode, SpiPins};

#[cfg(feature = "i2c")]
pub use una_hal::i2c::I2c;

#[cfg(feature = "adc")]
pub use una_hal::adc::Adc;

#[cfg(feature = "pwm")]
pub use una_hal::pwm::Pwm;

#[cfg(feature = "eeprom")]
pub use una_hal::eeprom::Eeprom;

#[cfg(feature = "watchdog")]
pub use una_hal::watchdog::Watchdog;

#[cfg(feature = "power")]
pub use una_hal::power::{Peripheral, Power, SleepMode};
