//! A minimal, direct and fast embedded Rust framework.
//!
//! Select exactly one MCU feature and use the target-specific configuration
//! from the examples.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub use uvi_core::{
    Baud, Bytes, Current, Error, Frequency, Percent, Power as ElectricPower, Result, Time, Units,
    Voltage,
};
pub use uvi_macros::{irq, main, ram, setup, trap, update};

#[cfg(all(feature = "clock", target_arch = "avr"))]
pub use uvi_core::clock::Clock;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use uvi_core::gpio::{InputPin, Mode, OutputPin, Pin, PinOps, StaticPin};

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use uvi_core::pin;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use uvi_core::pins;

#[cfg(all(feature = "adc", target_arch = "avr"))]
pub use uvi_core::adc;

#[cfg(all(feature = "pwm", target_arch = "avr"))]
pub use uvi_core::pwm;

#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use uvi_core::uart;
#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use uvi_core::uart::{Uart, UartBuffers};
#[cfg(all(feature = "uart", target_arch = "avr"))]
pub use uvi_core::uart_buffers;

#[cfg(all(feature = "spi", target_arch = "avr"))]
pub use uvi_core::spi;

#[cfg(all(feature = "i2c", target_arch = "avr"))]
pub use uvi_core::i2c;

#[cfg(all(feature = "delay", target_arch = "avr"))]
pub use uvi_core::delay::delay;

#[cfg(all(feature = "timer", target_arch = "avr"))]
pub use uvi_core::timer::{HwTimer, Instant, Timer};

#[cfg(all(feature = "uart", target_arch = "avr"))]
#[cfg(all(feature = "spi", target_arch = "avr"))]
pub use uvi_core::spi::{Spi, SpiMode};

#[cfg(all(feature = "i2c", target_arch = "avr"))]
pub use uvi_core::i2c::I2c;

#[cfg(all(feature = "adc", target_arch = "avr"))]
pub use uvi_core::adc::Adc;

#[cfg(all(feature = "pwm", target_arch = "avr"))]
pub use uvi_core::pwm::Pwm;

#[cfg(all(feature = "eeprom", target_arch = "avr"))]
pub use uvi_core::eeprom::Eeprom;

#[cfg(all(feature = "flash", target_arch = "avr"))]
pub use uvi_core::flash::Flash;

#[cfg(all(feature = "watchdog", target_arch = "avr"))]
pub use uvi_core::watchdog::Watchdog;

#[cfg(all(feature = "power", target_arch = "avr"))]
pub use uvi_core::power::{Peripheral, Power, SleepMode};

#[cfg(feature = "pid")]
pub use uvi_core::pid::Pid;

#[cfg(feature = "filter")]
pub use uvi_core::filter::{Ema, Hysteresis, Median, MovingAverage};

#[cfg(feature = "ramp")]
pub use uvi_core::ramp::Ramp;

#[cfg(feature = "button")]
pub use uvi_core::button::Button;

#[cfg(feature = "encoder")]
pub use uvi_core::encoder::Encoder;

#[cfg(all(feature = "stepper", target_arch = "avr"))]
pub use uvi_core::stepper::{StepDir, Stepper};

#[cfg(all(feature = "tone", target_arch = "avr"))]
pub use uvi_core::tone::{Tone, midi};

#[cfg(all(feature = "servo", target_arch = "avr"))]
pub use uvi_core::servo::{SERVO_CHANNELS, Servo};

#[cfg(target_arch = "avr")]
pub use uvi_hal::irq;
#[cfg(target_arch = "avr")]
pub use uvi_hal::pac::device as pac;
