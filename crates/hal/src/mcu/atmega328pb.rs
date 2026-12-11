//! `ATmega328PB` metadata.
//!
//! The Arduino Uno header pins (0..19) keep their `ATmega328P` numbering. The
//! second USART, SPI and TWI instances exist in hardware but only the primary
//! instance is exposed by the framework; USART1 is exposed on PB3/PB4.

/// Human-readable chip name.
pub(super) const NAME: &str = "ATmega328PB";

#[cfg(feature = "adc")]
use super::Adc;
#[cfg(feature = "adc")]
use super::AdcKind;
#[cfg(feature = "eeprom")]
use super::Eeprom;
#[cfg(feature = "flash")]
use super::Flash;
#[cfg(feature = "gpio")]
use super::Pin;
#[cfg(feature = "power")]
use super::Power;
#[cfg(feature = "power")]
use super::Sleep;
#[cfg(any(feature = "pwm", feature = "timer"))]
use super::Timer;
#[cfg(feature = "uart")]
use super::Uart;

/// Board pins exposed by the Arduino Uno layout.
#[cfg(feature = "gpio")]
pub(super) const PIN_COUNT: u8 = 20;

/// Timer slots used by the PWM state table.
#[cfg(feature = "pwm")]
pub(super) const TIMER_SLOTS: usize = 5;

#[cfg(feature = "gpio")]
const PIND: u16 = 0x29;
/// Number of USART instances.
#[cfg(feature = "uart")]
pub(super) const UART_COUNT: u8 = 2;

#[cfg(feature = "gpio")]
const PINB: u16 = 0x23;
#[cfg(feature = "gpio")]
const PINC: u16 = 0x26;

/// Maps an Arduino-style pin number.
#[cfg(feature = "gpio")]
pub(super) const fn pin(number: u8) -> Option<Pin> {
    match number {
        0..=7 => Some(Pin::at(PIND, number)),
        8..=13 => Some(Pin::at(PINB, number - 8)),
        14..=19 => Some(Pin::at(PINC, number - 14)),
        _ => None,
    }
}

/// Returns a USART instance.
#[cfg(feature = "uart")]
pub(super) const fn uart(id: u8) -> Option<Uart> {
    match id {
        0 => Some(Uart { base: 0xC0 }),
        1 => Some(Uart { base: 0xC8 }),
        _ => None,
    }
}

/// Returns the USART pins.
#[cfg(feature = "uart")]
pub(super) const fn uart_pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        1 => Some((11, 12)),
        _ => None,
    }
}

/// Returns the SPI base address.
#[cfg(feature = "spi")]
pub(super) const fn spi(id: u8) -> Option<u16> {
    match id {
        0 => Some(0x4C),
        _ => None,
    }
}

/// Returns the SPI pins.
#[cfg(feature = "spi")]
pub(super) const fn spi_pins(id: u8) -> Option<(u8, u8, u8, u8)> {
    match id {
        0 => Some((13, 12, 11, 10)),
        _ => None,
    }
}

/// Returns the TWI base address.
#[cfg(feature = "i2c")]
pub(super) const fn twi(id: u8) -> Option<u16> {
    match id {
        0 => Some(0xB8),
        _ => None,
    }
}

/// Returns the TWI pins.
#[cfg(feature = "i2c")]
pub(super) const fn twi_pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((18, 19)),
        _ => None,
    }
}

/// Returns the ADC addresses.
#[cfg(feature = "adc")]
pub(super) const fn adc(id: u8) -> Option<Adc> {
    match id {
        0 => Some(Adc {
            admux: 0x7C,
            adcsra: 0x7A,
            adcsrb: 0x7B,
            data: 0x78,
            didr0: 0x7E,
            didr1: 0,
            kind: AdcKind::Classic,
        }),
        _ => None,
    }
}

/// Maps an analog pin.
#[cfg(feature = "adc")]
pub(super) const fn adc_channel(number: u8) -> Option<u8> {
    match number {
        14..=19 => Some(number - 14),
        _ => None,
    }
}

/// Returns a timer.
#[cfg(any(feature = "pwm", feature = "timer"))]
pub(super) const fn timer(id: u8) -> Option<Timer> {
    match id {
        0 => Some(Timer {
            control_a: 0x44,
            control_b: 0x45,
            #[cfg(feature = "timer")]
            counter: 0x46,
            compare: [0x47, 0x48, 0],
            #[cfg(feature = "pwm")]
            top: 0,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: false,
            #[cfg(feature = "pwm")]
            fixed: Some((255, 512)),
        }),
        1 => Some(Timer {
            control_a: 0x80,
            control_b: 0x81,
            #[cfg(feature = "timer")]
            counter: 0x84,
            compare: [0x88, 0x8A, 0],
            #[cfg(feature = "pwm")]
            top: 0x86,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: true,
            #[cfg(feature = "pwm")]
            fixed: None,
        }),
        2 => Some(Timer {
            control_a: 0xB0,
            control_b: 0xB1,
            #[cfg(feature = "timer")]
            counter: 0xB2,
            compare: [0xB3, 0xB4, 0],
            #[cfg(feature = "pwm")]
            top: 0,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: false,
            #[cfg(feature = "pwm")]
            fixed: Some((255, 512)),
        }),
        3 => Some(Timer {
            control_a: 0x90,
            control_b: 0x91,
            #[cfg(feature = "timer")]
            counter: 0x94,
            compare: [0x98, 0x9A, 0],
            #[cfg(feature = "pwm")]
            top: 0x96,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: true,
            #[cfg(feature = "pwm")]
            fixed: None,
        }),
        4 => Some(Timer {
            control_a: 0xA0,
            control_b: 0xA1,
            #[cfg(feature = "timer")]
            counter: 0xA4,
            compare: [0xA8, 0xAA, 0],
            #[cfg(feature = "pwm")]
            top: 0xA6,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: true,
            #[cfg(feature = "pwm")]
            fixed: None,
        }),
        _ => None,
    }
}

/// Maps a PWM pin.
#[cfg(feature = "pwm")]
pub(super) const fn pwm(number: u8) -> Option<(u8, u8)> {
    match number {
        3 => Some((2, 1)),
        5 => Some((0, 1)),
        6 => Some((0, 0)),
        9 => Some((1, 0)),
        10 => Some((1, 1)),
        11 => Some((2, 0)),
        _ => None,
    }
}

/// Returns the EEPROM addresses.
#[cfg(feature = "eeprom")]
pub(super) const fn eeprom(id: u8) -> Option<Eeprom> {
    match id {
        0 => Some(Eeprom {
            eecr: 0x3F,
            eedr: 0x40,
            eear: 0x41,
            capacity: 1024,
        }),
        _ => None,
    }
}

/// Returns the flash geometry.
#[cfg(feature = "flash")]
pub(super) const fn flash(id: u8) -> Option<Flash> {
    match id {
        0 => Some(Flash {
            spmcsr: 0x37,
            capacity: 32 * 1024,
            page: 128,
            rampz: false,
        }),
        _ => None,
    }
}

/// Returns the power registers.
#[cfg(feature = "power")]
pub(super) const fn power() -> Power {
    Power {
        prr0: 0x64,
        prr1: 0x65,
    }
}

/// Returns the sleep register.
#[cfg(feature = "power")]
pub(super) const fn sleep() -> Sleep {
    Sleep {
        reg: 0x53,
        se: 0x01,
        shift: 1,
    }
}

/// Returns the watchdog register.
#[cfg(feature = "watchdog")]
pub(super) const fn wdt(id: u8) -> Option<u16> {
    match id {
        0 => Some(0x60),
        _ => None,
    }
}
