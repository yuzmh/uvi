//! `ATtiny84` metadata.
//!
//! Pins use a port-based numbering: `PA0..PA7` are 0..7 and `PB0..PB3` are
//! 8..11. The device has no USART, SPI or TWI (only the USI, which is not
//! exposed), so those features are rejected at compile time.

/// Human-readable chip name.
pub(super) const NAME: &str = "ATtiny84";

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

/// Board pins.
#[cfg(feature = "gpio")]
pub(super) const PIN_COUNT: u8 = 12;

/// Timer slots used by the PWM state table.
#[cfg(feature = "pwm")]
pub(super) const TIMER_SLOTS: usize = 2;

#[cfg(feature = "gpio")]
const PINA: u16 = 0x39;
/// Number of USART instances.
#[cfg(feature = "uart")]
pub(super) const UART_COUNT: u8 = 0;

#[cfg(feature = "gpio")]
const PINB: u16 = 0x36;

/// Maps a port-based pin number.
#[cfg(feature = "gpio")]
pub(super) const fn pin(number: u8) -> Option<Pin> {
    match number {
        0..=7 => Some(Pin::at(PINA, number)),
        8..=11 => Some(Pin::at(PINB, number - 8)),
        _ => None,
    }
}

/// These parts have no USART.
#[cfg(feature = "uart")]
pub(super) const fn uart(_id: u8) -> Option<Uart> {
    None
}

/// These parts have no USART.
#[cfg(feature = "uart")]
pub(super) const fn uart_pins(_id: u8) -> Option<(u8, u8)> {
    None
}

/// These parts have no SPI peripheral.
#[cfg(feature = "spi")]
pub(super) const fn spi(_id: u8) -> Option<u16> {
    None
}

/// These parts have no SPI peripheral.
#[cfg(feature = "spi")]
pub(super) const fn spi_pins(_id: u8) -> Option<(u8, u8, u8, u8)> {
    None
}

/// These parts have no TWI peripheral.
#[cfg(feature = "i2c")]
pub(super) const fn twi(_id: u8) -> Option<u16> {
    None
}

/// These parts have no TWI peripheral.
#[cfg(feature = "i2c")]
pub(super) const fn twi_pins(_id: u8) -> Option<(u8, u8)> {
    None
}

/// Returns the ADC addresses.
#[cfg(feature = "adc")]
pub(super) const fn adc(id: u8) -> Option<Adc> {
    match id {
        0 => Some(Adc {
            admux: 0x27,
            adcsra: 0x26,
            adcsrb: 0x23,
            data: 0x24,
            didr0: 0x21,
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
        0..=7 => Some(number),
        _ => None,
    }
}

/// Returns a timer.
#[cfg(any(feature = "pwm", feature = "timer"))]
pub(super) const fn timer(id: u8) -> Option<Timer> {
    match id {
        0 => Some(Timer {
            control_a: 0x50,
            control_b: 0x53,
            #[cfg(feature = "timer")]
            counter: 0x52,
            compare: [0x56, 0x5C, 0],
            #[cfg(feature = "pwm")]
            top: 0,
            #[cfg(any(feature = "pwm", feature = "timer"))]
            wide: false,
            #[cfg(feature = "pwm")]
            fixed: Some((255, 512)),
        }),
        1 => Some(Timer {
            control_a: 0x4F,
            control_b: 0x4E,
            #[cfg(feature = "timer")]
            counter: 0x4C,
            compare: [0x4A, 0x48, 0],
            #[cfg(feature = "pwm")]
            top: 0x44,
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
        2 => Some((0, 0)),
        5 => Some((1, 1)),
        6 => Some((1, 0)),
        7 => Some((0, 1)),
        _ => None,
    }
}

/// Returns the EEPROM addresses.
#[cfg(feature = "eeprom")]
pub(super) const fn eeprom(id: u8) -> Option<Eeprom> {
    match id {
        0 => Some(Eeprom {
            eecr: 0x3C,
            eedr: 0x3D,
            eear: 0x3E,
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
        prr0: 0x20,
        prr1: 0,
    }
}

/// Returns the sleep register.
#[cfg(feature = "power")]
pub(super) const fn sleep() -> Sleep {
    Sleep {
        reg: 0x55,
        se: 0x20,
        shift: 3,
    }
}

/// Returns the watchdog register.
#[cfg(feature = "watchdog")]
pub(super) const fn wdt(id: u8) -> Option<u16> {
    match id {
        0 => Some(0x41),
        _ => None,
    }
}
