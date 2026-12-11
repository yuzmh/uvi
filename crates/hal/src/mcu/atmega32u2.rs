//! `ATmega16U2`/`ATmega32U2` metadata.
//!
//! These parts have no Arduino board, so pins use a port-based numbering:
//! `PB0..PB7` are 0..7, `PC0..PC7` are 8..15 and `PD0..PD7` are 16..23.
//! The device has no ADC and no TWI. PWM outputs are not mapped because the
//! package pin functions differ between the 16U2 and 32U2.

/// Human-readable chip name.
pub(super) const NAME: &str = "ATmega32U2";

#[cfg(feature = "adc")]
use super::Adc;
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
pub(super) const PIN_COUNT: u8 = 24;

/// Timer slots used by the PWM state table.
#[cfg(feature = "pwm")]
pub(super) const TIMER_SLOTS: usize = 2;

#[cfg(all(feature = "flash", usb16u2))]
const FLASH_BYTES: u32 = 16 * 1024;
#[cfg(all(feature = "flash", not(usb16u2)))]
const FLASH_BYTES: u32 = 32 * 1024;

#[cfg(all(feature = "eeprom", usb16u2))]
const EEPROM_BYTES: u16 = 512;
#[cfg(all(feature = "eeprom", not(usb16u2)))]
const EEPROM_BYTES: u16 = 1024;

/// Number of USART instances.
#[cfg(feature = "uart")]
pub(super) const UART_COUNT: u8 = 1;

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
        0..=7 => Some(Pin::at(PINB, number)),
        8..=15 => Some(Pin::at(PINC, number - 8)),
        16..=23 => Some(Pin::at(PIND, number - 16)),
        _ => None,
    }
}

/// Returns the single USART.
#[cfg(feature = "uart")]
pub(super) const fn uart(id: u8) -> Option<Uart> {
    match id {
        0 => Some(Uart { base: 0xC8 }),
        _ => None,
    }
}

/// Returns the USART pins.
#[cfg(feature = "uart")]
pub(super) const fn uart_pins(id: u8) -> Option<(u8, u8)> {
    match id {
        0 => Some((19, 18)),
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
        0 => Some((15, 14, 13, 12)),
        _ => None,
    }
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

/// These parts have no ADC.
#[cfg(feature = "adc")]
pub(super) const fn adc(_id: u8) -> Option<Adc> {
    None
}

/// These parts have no ADC.
#[cfg(feature = "adc")]
pub(super) const fn adc_channel(_number: u8) -> Option<u8> {
    None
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
            compare: [0x88, 0x8A, 0x8C],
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
///
/// `PB7` is shared by `OC0A` and `OC1C`; the framework exposes the Timer0
/// function. `OC1C` is therefore not mapped.
#[cfg(feature = "pwm")]
pub(super) const fn pwm(number: u8) -> Option<(u8, u8)> {
    match number {
        7 => Some((0, 0)),
        13 => Some((1, 1)),
        14 => Some((1, 0)),
        16 => Some((0, 1)),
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
            capacity: EEPROM_BYTES,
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
            capacity: FLASH_BYTES,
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
