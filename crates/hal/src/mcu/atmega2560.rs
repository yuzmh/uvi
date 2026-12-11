//! `ATmega2560` metadata.

/// Human-readable chip name.
pub(super) const NAME: &str = "ATmega2560";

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

/// Board pins exposed by the Arduino Mega 2560 layout.
#[cfg(feature = "gpio")]
pub(super) const PIN_COUNT: u8 = 70;

/// Timer slots used by the PWM state table.
#[cfg(feature = "pwm")]
pub(super) const TIMER_SLOTS: usize = 6;

#[cfg(feature = "gpio")]
const PINA: u16 = 0x20;
/// Number of USART instances.
#[cfg(feature = "uart")]
pub(super) const UART_COUNT: u8 = 4;

#[cfg(feature = "gpio")]
const PINB: u16 = 0x23;
#[cfg(feature = "gpio")]
const PINC: u16 = 0x26;
#[cfg(feature = "gpio")]
const PIND: u16 = 0x29;
#[cfg(feature = "gpio")]
const PINE: u16 = 0x2C;
#[cfg(feature = "gpio")]
const PINF: u16 = 0x2F;
#[cfg(feature = "gpio")]
const PING: u16 = 0x32;
#[cfg(feature = "gpio")]
const PINH: u16 = 0x100;
#[cfg(feature = "gpio")]
const PINJ: u16 = 0x103;
#[cfg(feature = "gpio")]
const PINK: u16 = 0x106;
#[cfg(feature = "gpio")]
const PINL: u16 = 0x109;

/// Maps an Arduino-style pin number.
#[cfg(feature = "gpio")]
pub(super) const fn pin(number: u8) -> Option<Pin> {
    let (port, bit) = match number {
        0 => (PINE, 0),
        1 => (PINE, 1),
        2 => (PINE, 4),
        3 => (PINE, 5),
        4 => (PING, 5),
        5 => (PINE, 3),
        6 => (PINH, 3),
        7 => (PINH, 4),
        8 => (PINH, 5),
        9 => (PINH, 6),
        10..=13 => (PINB, number - 10 + 4),
        14 => (PINJ, 1),
        15 => (PINJ, 0),
        16 => (PINH, 1),
        17 => (PINH, 0),
        18 => (PIND, 3),
        19 => (PIND, 2),
        20 => (PIND, 1),
        21 => (PIND, 0),
        22..=29 => (PINA, number - 22),
        30..=37 => (PINC, 37 - number),
        38 => (PIND, 7),
        39 => (PING, 2),
        40 => (PING, 1),
        41 => (PING, 0),
        42..=49 => (PINL, 49 - number),
        50..=53 => (PINB, 53 - number),
        54..=61 => (PINF, number - 54),
        62..=69 => (PINK, number - 62),
        _ => return None,
    };

    Some(Pin::at(port, bit))
}

/// Returns a USART instance.
#[cfg(feature = "uart")]
pub(super) const fn uart(id: u8) -> Option<Uart> {
    match id {
        0 => Some(Uart { base: 0xC0 }),
        1 => Some(Uart { base: 0xC8 }),
        2 => Some(Uart { base: 0xD0 }),
        3 => Some(Uart { base: 0xD8 }),
        _ => None,
    }
}

/// Returns the USART pins.
#[cfg(feature = "uart")]
pub(super) const fn uart_pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((1, 0)),
        1 => Some((18, 19)),
        2 => Some((16, 17)),
        3 => Some((14, 15)),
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
        0 => Some((52, 50, 51, 53)),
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
        0 => Some((20, 21)),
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
            didr1: 0x7D,
            kind: AdcKind::Mega,
        }),
        _ => None,
    }
}

/// Maps an analog pin.
#[cfg(feature = "adc")]
pub(super) const fn adc_channel(number: u8) -> Option<u8> {
    match number {
        54..=61 => Some(number - 54),
        62..=69 => Some(8 + (number - 62)),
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
            compare: [0x98, 0x9A, 0x9C],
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
            compare: [0xA8, 0xAA, 0xAC],
            #[cfg(feature = "pwm")]
            top: 0xA6,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: true,
            #[cfg(feature = "pwm")]
            fixed: None,
        }),
        5 => Some(Timer {
            control_a: 0xC0,
            control_b: 0xC1,
            #[cfg(feature = "timer")]
            counter: 0xC4,
            compare: [0xC8, 0xCA, 0xCC],
            #[cfg(feature = "pwm")]
            top: 0xC6,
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
        2 => Some((3, 1)),
        3 => Some((3, 2)),
        4 => Some((0, 1)),
        5 => Some((3, 0)),
        6 => Some((4, 0)),
        7 => Some((4, 1)),
        8 => Some((4, 2)),
        9 => Some((2, 1)),
        10 => Some((2, 0)),
        11 => Some((1, 0)),
        12 => Some((1, 1)),
        13 => Some((0, 0)),
        44 => Some((5, 2)),
        45 => Some((5, 1)),
        46 => Some((5, 0)),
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
            capacity: 4096,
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
            capacity: 256 * 1024,
            page: 256,
            rampz: true,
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
