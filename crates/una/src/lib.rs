//! A minimal, direct and fast embedded Rust framework.
//!
//! Select exactly one MCU feature and use the target-specific configuration
//! from the examples.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(all(
    target_arch = "avr",
    not(any(feature = "atmega328p", feature = "atmega32u4", feature = "atmega2560"))
))]
compile_error!("select exactly one MCU feature: `atmega328p`, `atmega32u4` or `atmega2560`");

#[cfg(all(target_arch = "avr", feature = "atmega328p", feature = "atmega32u4"))]
compile_error!("`atmega328p` and `atmega32u4` are mutually exclusive");

#[cfg(all(target_arch = "avr", feature = "atmega328p", feature = "atmega2560"))]
compile_error!("`atmega328p` and `atmega2560` are mutually exclusive");

#[cfg(all(target_arch = "avr", feature = "atmega32u4", feature = "atmega2560"))]
compile_error!("`atmega32u4` and `atmega2560` are mutually exclusive");

pub use una_core::{
    Baud, Bytes, Current, Error, Frequency, Percent, Power as ElectricPower, Result, Time, Units,
    Voltage,
};
pub use una_macros::{irq, main, ram, setup, trap, update};

#[cfg(all(feature = "clock", target_arch = "avr"))]
pub use una_core::clock::Clock;

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use una_core::gpio::{Mode, Pin};

/// Creates a [`Pin`] and rejects an invalid pin number at compile time.
///
/// The pin number must be a constant expression. The macro expands to
/// `Pin::new(number, mode)` and panics if the pin is already owned. Use
/// [`Pin::new`] directly when a fallible runtime path is required.
///
/// ```
/// use una::{pin, Mode};
///
/// let led = pin!(13, Mode::Output);
/// # let _ = led;
/// ```
#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[macro_export]
macro_rules! pin {
    ($number:expr, $mode:expr) => {{
        const _: () = assert!(
            $crate::Pin::is_valid($number),
            "una: pin number does not exist on the selected MCU"
        );

        match $crate::Pin::new($number, $mode) {
            ::core::result::Result::Ok(pin) => pin,
            ::core::result::Result::Err(_) => {
                ::core::panic!("una: pin is already in use")
            }
        }
    }};
}

#[cfg(all(feature = "delay", target_arch = "avr"))]
pub use una_core::delay::delay;

#[cfg(all(feature = "timer", target_arch = "avr"))]
pub use una_core::timer::{HwTimer, Instant, Timer};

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
