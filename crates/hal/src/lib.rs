//! Low-level, zero-cost register layer for una.
//!
//! Each module exposes the smallest useful hardware operation and uses plain
//! integers or small handles in its interface. Board policies, ownership, unit
//! conversion, and error mapping live in `una-core`, so this layer can grow
//! implementations for additional architectures without changing the public
//! framework API.
//!
//! Modules are compiled only for the selected architecture and feature set.

#![no_std]
#![cfg_attr(target_arch = "avr", feature(asm_experimental_arch))]
#![cfg_attr(
    all(target_arch = "avr", feature = "timer"),
    feature(abi_avr_interrupt)
)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

#[cfg(any(feature = "atmega328p", feature = "atmega32u4", feature = "atmega2560"))]
use avr_device as _;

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

#[cfg(target_arch = "avr")]
pub mod clock;
#[cfg(target_arch = "avr")]
pub mod irq;
#[cfg(target_arch = "avr")]
pub mod pac;

#[cfg(all(target_arch = "avr", feature = "gpio"))]
pub mod gpio;

#[cfg(all(target_arch = "avr", feature = "delay"))]
pub mod delay;

#[cfg(all(target_arch = "avr", feature = "timer"))]
pub mod timer;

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

#[cfg(all(target_arch = "avr", feature = "pwm", feature = "atmega32u4"))]
mod pwm4;

#[cfg(all(target_arch = "avr", feature = "eeprom"))]
pub mod eeprom;

#[cfg(all(target_arch = "avr", feature = "flash"))]
pub mod flash;

#[cfg(all(target_arch = "avr", feature = "watchdog"))]
pub mod watchdog;

#[cfg(all(target_arch = "avr", feature = "power"))]
pub mod power;
