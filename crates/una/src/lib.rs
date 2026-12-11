//! A minimal, direct and fast embedded Rust framework.
//!
//! Select exactly one MCU feature and use the target-specific configuration
//! from the examples.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub use una_core::{
    Baud, Bytes, Current, Error, Frequency, Percent, Power as ElectricPower, Result, Time, Units,
    Voltage,
};
pub use una_macros::{irq, main, ram, setup, trap, update};

#[cfg(all(feature = "clock", target_arch = "avr"))]
pub use una_core::clock::Clock;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use una_core::gpio::{Mode, Pin, StaticPin};

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use una_core::pin;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use una_core::pins;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use una_core::{pin_alias, try_pin, try_pins};

#[cfg(all(feature = "adc", target_arch = "avr"))]
pub use una_core::adc;

#[cfg(all(feature = "pwm", target_arch = "avr"))]
pub use una_core::pwm;

#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use una_core::uart;

#[cfg(all(feature = "spi", target_arch = "avr"))]
pub use una_core::spi;

#[cfg(all(feature = "i2c", target_arch = "avr"))]
pub use una_core::i2c;

#[cfg(all(feature = "delay", target_arch = "avr"))]
pub use una_core::delay::delay;

#[cfg(all(
    feature = "timer",
    target_arch = "avr",
    not(any(feature = "attiny85", feature = "attiny84"))
))]
pub use una_core::timer::HwTimer;

#[cfg(all(feature = "timer", target_arch = "avr"))]
pub use una_core::timer::{Instant, Timer};

#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use una_core::uart::Uart;

#[cfg(all(feature = "spi", target_arch = "avr"))]
pub use una_core::spi::{Spi, SpiMode, SpiPins};

#[cfg(all(feature = "i2c", target_arch = "avr"))]
pub use una_core::i2c::I2c;

#[cfg(all(feature = "adc", target_arch = "avr"))]
pub use una_core::adc::Adc;

#[cfg(all(feature = "pwm", target_arch = "avr"))]
pub use una_core::pwm::Pwm;

#[cfg(all(feature = "eeprom", target_arch = "avr"))]
pub use una_core::eeprom::Eeprom;

#[cfg(all(feature = "flash", target_arch = "avr"))]
pub use una_core::flash::Flash;

#[cfg(all(feature = "watchdog", target_arch = "avr"))]
pub use una_core::watchdog::Watchdog;

#[cfg(all(feature = "power", target_arch = "avr"))]
pub use una_core::power::{Peripheral, Power, SleepMode};

#[cfg(target_arch = "avr")]
pub use una_hal::irq;
#[cfg(target_arch = "avr")]
pub use una_hal::pac::device as pac;
