//! `ATtiny88` metadata.
//!
//! Pins use a port-based numbering: `PA0..PA3` are 0..3, `PB0..PB7` are 8..15,
//! `PC0..PC7` are 16..23 and `PD0..PD7` are 24..31. The device has no USART,
//! so the `uart` feature is rejected at compile time.

/// Human-readable chip name.
pub(super) const NAME: &str = "ATtiny88";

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

/// Board pins under the port-based numbering.
#[cfg(feature = "gpio")]
pub(super) const PIN_COUNT: u8 = 28;

/// Timer slots used by the PWM state table.
#[cfg(feature = "pwm")]
pub(super) const TIMER_SLOTS: usize = 2;

#[cfg(feature = "gpio")]
const PINA: u16 = 0x2C;
/// Number of USART instances.
#[cfg(feature = "uart")]
pub(super) const UART_COUNT: u8 = 0;

#[cfg(feature = "gpio")]
const PINB: u16 = 0x23;
#[cfg(feature = "gpio")]
const PINC: u16 = 0x26;
#[cfg(feature = "gpio")]
const PIND: u16 = 0x29;

/// Maps a port-based pin number.
#[cfg(feature = "gpio")]
pub(super) const fn pin(number: u8) -> Option<Pin> {
    match number {
        0..=3 => Some(Pin::at(PINA, number)),
        8..=15 => Some(Pin::at(PINB, number - 8)),
        16..=23 => Some(Pin::at(PINC, number - 16)),
        24..=31 => Some(Pin::at(PIND, number - 24)),
        _ => None,
    }
}

/// This part has no USART.
#[cfg(feature = "uart")]
pub(super) const fn uart(_id: u8) -> Option<Uart> {
    None
}

/// This part has no USART.
#[cfg(feature = "uart")]
pub(super) const fn uart_pins(_id: u8) -> Option<(u8, u8)> {
    None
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
        16..=23 => Some(number - 16),
        _ => None,
    }
}

/// Returns a timer.
#[cfg(any(feature = "pwm", feature = "timer"))]
pub(super) const fn timer(id: u8) -> Option<Timer> {
    match id {
        0 => Some(Timer {
            control_a: 0x45,
            control_b: 0x44,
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
        _ => None,
    }
}

/// Maps a PWM pin.
#[cfg(feature = "pwm")]
pub(super) const fn pwm(number: u8) -> Option<(u8, u8)> {
    match number {
        9 => Some((1, 1)),
        10 => Some((1, 0)),
        29 => Some((0, 1)),
        30 => Some((0, 0)),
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
            capacity: 512,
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
            capacity: 8 * 1024,
            page: 64,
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
        prr1: 0,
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
