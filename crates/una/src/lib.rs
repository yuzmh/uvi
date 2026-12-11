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

#[cfg(all(feature = "timer", target_arch = "avr"))]
pub use una_core::timer::{HwTimer, Instant, Timer};

#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use una_core::uart::{RX_CAPACITY, TX_CAPACITY, Uart};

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

#[cfg(feature = "math")]
pub use una_core::math;

#[cfg(feature = "pid")]
pub use una_core::pid::Pid;

#[cfg(feature = "filter")]
pub use una_core::filter::{Ema, Hysteresis, Median, MovingAverage};

#[cfg(feature = "ramp")]
pub use una_core::ramp::{Ramp, Slew};

#[cfg(feature = "button")]
pub use una_core::button::Button;

#[cfg(all(feature = "button", feature = "timer", target_arch = "avr"))]
pub use una_core::button::ButtonPin;

#[cfg(feature = "encoder")]
pub use una_core::encoder::{Direction, Encoder};

#[cfg(all(feature = "encoder", feature = "gpio", target_arch = "avr"))]
pub use una_core::encoder::EncoderPins;

#[cfg(all(feature = "stepper", target_arch = "avr"))]
pub use una_core::stepper::{StepDir, Stepper};

#[cfg(all(feature = "tone", target_arch = "avr"))]
pub use una_core::tone::{Note, Tone, midi};

#[cfg(all(feature = "servo", target_arch = "avr"))]
pub use una_core::servo::{SERVO_CHANNELS, Servo};

#[cfg(target_arch = "avr")]
pub use una_hal::irq;
#[cfg(target_arch = "avr")]
pub use una_hal::pac::device as pac;
