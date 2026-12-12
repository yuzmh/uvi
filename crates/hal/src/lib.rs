//! Low-level, zero-cost register layer for uvi.
//!
//! Each module exposes the smallest useful hardware operation and uses plain
//! integers or small handles in its interface. Board policies, ownership, unit
//! conversion, and error mapping live in `uvi-core`, so this layer can grow
//! implementations for additional architectures without changing the public
//! framework API.
//!
//! Modules are compiled only for the selected architecture and feature set.
//! Device-specific addresses and pin maps live in `mcu`, which is compiled
//! from exactly one chip module selected by Cargo features.

#![no_std]
#![cfg_attr(target_arch = "avr", feature(asm_experimental_arch))]
#![cfg_attr(
    all(target_arch = "avr", feature = "timer"),
    feature(abi_avr_interrupt)
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

#[cfg(any(
    feature = "atmega328p",
    feature = "atmega328pb",
    feature = "atmega32u4",
    feature = "atmega16u4",
    feature = "atmega2560",
    feature = "atmega32u2",
    feature = "atmega1284p",
    feature = "attiny85",
    feature = "attiny84",
    feature = "attiny88"
))]
use avr_device as _;

#[cfg(all(
    target_arch = "avr",
    feature = "uart",
    any(feature = "attiny85", feature = "attiny84", feature = "attiny88")
))]
compile_error!("the selected ATtiny has no USART; disable the `uart` feature");

#[cfg(all(
    target_arch = "avr",
    feature = "i2c",
    any(feature = "attiny85", feature = "attiny84", feature = "atmega32u2")
))]
compile_error!("the selected MCU has no TWI peripheral; disable the `i2c` feature");

#[cfg(all(
    target_arch = "avr",
    feature = "spi",
    any(feature = "attiny85", feature = "attiny84")
))]
compile_error!("the selected ATtiny has no SPI peripheral; disable the `spi` feature");

#[cfg(all(target_arch = "avr", feature = "adc", feature = "atmega32u2"))]
compile_error!("the ATmega32U2 has no ADC; disable the `adc` feature");

#[cfg(all(target_arch = "avr", feature = "servo", feature = "attiny85"))]
compile_error!("the ATtiny85 has no 16-bit timer for `servo`; disable the `servo` feature");

#[cfg(all(
    target_arch = "avr",
    any(
        feature = "gpio",
        feature = "uart",
        feature = "spi",
        feature = "i2c",
        feature = "adc",
        feature = "pwm",
        feature = "timer",
        feature = "servo",
        feature = "eeprom",
        feature = "flash",
        feature = "watchdog",
        feature = "power"
    )
))]
mod mcu;

#[cfg(target_arch = "avr")]
pub mod clock;
#[cfg(target_arch = "avr")]
pub mod irq;
#[cfg(target_arch = "avr")]
pub mod pac;
#[cfg(target_arch = "avr")]
pub mod timers;

#[cfg(all(target_arch = "avr", feature = "gpio"))]
pub mod gpio;

#[cfg(all(target_arch = "avr", feature = "delay"))]
pub mod delay;

#[cfg(all(target_arch = "avr", feature = "timer"))]
pub mod timer;

#[cfg(all(target_arch = "avr", feature = "servo"))]
pub mod servo;

#[cfg(all(target_arch = "avr", feature = "timer"))]
mod timer0;

#[cfg(all(target_arch = "avr", feature = "uart"))]
pub mod uart;

#[cfg(all(target_arch = "avr", feature = "spi"))]
pub mod spi;

#[cfg(all(target_arch = "avr", feature = "i2c"))]
pub mod i2c;

#[cfg(all(target_arch = "avr", feature = "adc"))]
pub mod adc;

#[cfg(all(target_arch = "avr", feature = "pwm"))]
pub mod pwm;

#[cfg(all(
    target_arch = "avr",
    feature = "pwm",
    any(feature = "atmega32u4", feature = "atmega16u4")
))]
mod pwm4;

#[cfg(all(target_arch = "avr", feature = "eeprom"))]
pub mod eeprom;

#[cfg(all(target_arch = "avr", feature = "flash"))]
pub mod flash;

#[cfg(all(target_arch = "avr", feature = "watchdog"))]
pub mod watchdog;

#[cfg(all(target_arch = "avr", feature = "power"))]
pub mod power;

/// Returns the number of Timer0 milliseconds vectors the PWM state table needs.
#[cfg(all(target_arch = "avr", feature = "pwm"))]
#[must_use]
pub const fn timer_slots() -> usize {
    mcu::timer_slots()
}
