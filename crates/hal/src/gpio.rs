//! Raw GPIO register operations and board pin metadata.

use crate::irq;

/// The selected MCU's pin count.
#[cfg(feature = "atmega328p")]
pub const PIN_COUNT: u8 = 20;

/// The selected MCU's pin count.
#[cfg(feature = "atmega32u4")]
pub const PIN_COUNT: u8 = 24;

/// The selected MCU's pin count.
#[cfg(feature = "atmega2560")]
pub const PIN_COUNT: u8 = 70;

#[cfg(feature = "atmega328p")]
const PIN_B: u16 = 0x23;
#[cfg(feature = "atmega328p")]
const PIN_C: u16 = 0x26;
#[cfg(feature = "atmega328p")]
const PIN_D: u16 = 0x29;

#[cfg(feature = "atmega32u4")]
const PIN_B: u16 = 0x23;
#[cfg(feature = "atmega32u4")]
const PIN_C: u16 = 0x26;
#[cfg(feature = "atmega32u4")]
const PIN_D: u16 = 0x29;
#[cfg(feature = "atmega32u4")]
const PIN_E: u16 = 0x2C;
#[cfg(feature = "atmega32u4")]
const PIN_F: u16 = 0x2F;

#[cfg(feature = "atmega2560")]
const PIN_A: u16 = 0x20;
#[cfg(feature = "atmega2560")]
const PIN_B: u16 = 0x23;
#[cfg(feature = "atmega2560")]
const PIN_C: u16 = 0x26;
#[cfg(feature = "atmega2560")]
const PIN_D: u16 = 0x29;
#[cfg(feature = "atmega2560")]
const PIN_E: u16 = 0x2C;
#[cfg(feature = "atmega2560")]
const PIN_F: u16 = 0x2F;
#[cfg(feature = "atmega2560")]
const PIN_G: u16 = 0x32;
#[cfg(feature = "atmega2560")]
const PIN_H: u16 = 0x100;
#[cfg(feature = "atmega2560")]
const PIN_J: u16 = 0x103;
#[cfg(feature = "atmega2560")]
const PIN_K: u16 = 0x106;
#[cfg(feature = "atmega2560")]
const PIN_L: u16 = 0x109;

/// The address of a pin's `PINx` register and its bit mask.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pin {
    /// Data-space address of `PINx`.
    pub port: u16,
    /// One-hot mask inside the port.
    pub mask: u8,
    /// Arduino-style pin number.
    pub number: u8,
}

/// Maps an Arduino-style pin number to its register location.
#[cfg(feature = "atmega328p")]
#[must_use]
pub const fn map(number: u8) -> Option<Pin> {
    match number {
        0..=7 => Some(Pin {
            port: PIN_D,
            mask: 1 << number,
            number,
        }),
        8..=13 => Some(Pin {
            port: PIN_B,
            mask: 1 << (number - 8),
            number,
        }),
        14..=19 => Some(Pin {
            port: PIN_C,
            mask: 1 << (number - 14),
            number,
        }),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its register location.
#[cfg(feature = "atmega32u4")]
#[must_use]
pub const fn map(number: u8) -> Option<Pin> {
    let (port, bit) = match number {
        0 => (PIN_D, 2),
        1 => (PIN_D, 3),
        2 => (PIN_D, 1),
        3 => (PIN_D, 0),
        4 => (PIN_D, 4),
        5 => (PIN_C, 6),
        6 => (PIN_D, 7),
        7 => (PIN_E, 6),
        8 => (PIN_B, 4),
        9 => (PIN_B, 5),
        10 => (PIN_B, 6),
        11 => (PIN_B, 7),
        12 => (PIN_D, 6),
        13 => (PIN_C, 7),
        14 => (PIN_B, 3),
        15 => (PIN_B, 1),
        16 => (PIN_B, 2),
        17 => (PIN_B, 0),
        18 => (PIN_F, 7),
        19 => (PIN_F, 6),
        20 => (PIN_F, 5),
        21 => (PIN_F, 4),
        22 => (PIN_F, 1),
        23 => (PIN_F, 0),
        _ => return None,
    };

    Some(Pin {
        port,
        mask: 1 << bit,
        number,
    })
}

/// Maps an Arduino-style pin number to its register location.
#[cfg(feature = "atmega2560")]
#[must_use]
pub const fn map(number: u8) -> Option<Pin> {
    let (port, bit) = match number {
        0 => (PIN_E, 0),
        1 => (PIN_E, 1),
        2 => (PIN_E, 4),
        3 => (PIN_E, 5),
        4 => (PIN_G, 5),
        5 => (PIN_E, 3),
        6 => (PIN_H, 3),
        7 => (PIN_H, 4),
        8 => (PIN_H, 5),
        9 => (PIN_H, 6),
        10..=13 => (PIN_B, number - 10 + 4),
        14 => (PIN_J, 1),
        15 => (PIN_J, 0),
        16 => (PIN_H, 1),
        17 => (PIN_H, 0),
        18 => (PIN_D, 3),
        19 => (PIN_D, 2),
        20 => (PIN_D, 1),
        21 => (PIN_D, 0),
        22..=29 => (PIN_A, number - 22),
        30..=37 => (PIN_C, 37 - number),
        38 => (PIN_D, 7),
        39 => (PIN_G, 2),
        40 => (PIN_G, 1),
        41 => (PIN_G, 0),
        42..=49 => (PIN_L, 49 - number),
        50..=53 => (PIN_B, 53 - number),
        54..=61 => (PIN_F, number - 54),
        62..=69 => (PIN_K, number - 62),
        _ => return None,
    };

    Some(Pin {
        port,
        mask: 1 << bit,
        number,
    })
}

/// Low-level electrical configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Config {
    /// High-impedance input.
    Input,
    /// Push-pull output driven low.
    Output,
    /// Input with the internal pull-up.
    InputPullup,
    /// Input with the internal pull-down.
    InputPulldown,
    /// Analog input with the digital buffer disabled.
    Analog,
    /// Open-drain released high.
    OutputOpenDrain,
    /// Open-drain released high through the internal pull-up.
    OutputOpenDrainPullup,
}

/// Applies an electrical configuration.
///
/// Returns `false` when the device cannot provide the requested configuration.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
#[must_use]
pub unsafe fn configure(pin: Pin, config: Config) -> bool {
    match config {
        Config::Output => {
            // SAFETY: the caller owns the pin.
            unsafe { drive_low(pin) };
            true
        }
        Config::Input | Config::OutputOpenDrain => {
            // SAFETY: the caller owns the pin.
            unsafe { release(pin, false) };
            true
        }
        Config::InputPullup | Config::OutputOpenDrainPullup => {
            // SAFETY: the caller owns the pin.
            unsafe { release(pin, true) };
            true
        }
        Config::InputPulldown => false,
        Config::Analog => {
            #[cfg(feature = "adc")]
            {
                crate::adc::map(pin.number).is_some_and(|channel| {
                    crate::adc::select(channel);
                    // SAFETY: the caller owns the pin.
                    unsafe { release(pin, false) };
                    true
                })
            }

            #[cfg(not(feature = "adc"))]
            {
                false
            }
        }
    }
}

/// Releases an open-drain pin to high impedance.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
pub unsafe fn release(pin: Pin, pullup: bool) {
    let ddr = pin.port + 1;
    let port = pin.port + 2;

    irq::free(|| {
        // SAFETY: both addresses belong to the same validated port.
        unsafe {
            let mut ddr_value = read(ddr);
            let mut port_value = read(port);

            ddr_value &= !pin.mask;

            if pullup {
                port_value |= pin.mask;
            } else {
                port_value &= !pin.mask;
            }

            write(ddr, ddr_value);
            write(port, port_value);
        }
    });
}

/// Drives an open-drain pin low.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
pub unsafe fn drive_low(pin: Pin) {
    let ddr = pin.port + 1;
    let port = pin.port + 2;

    irq::free(|| {
        // SAFETY: both addresses belong to the same validated port.
        unsafe {
            let mut ddr_value = read(ddr);
            let mut port_value = read(port);

            port_value &= !pin.mask;
            ddr_value |= pin.mask;

            write(port, port_value);
            write(ddr, ddr_value);
        }
    });
}

/// Drives a pin high or low.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
pub unsafe fn write_pin(pin: Pin, high: bool) {
    let port = pin.port + 2;

    irq::free(|| {
        // SAFETY: `port` is a validated `PORTx` register address.
        unsafe {
            let value = read(port);

            if high {
                write(port, value | pin.mask);
            } else {
                write(port, value & !pin.mask);
            }
        }
    });
}

/// Reads a pin.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
#[must_use]
pub unsafe fn read_pin(pin: Pin) -> bool {
    // SAFETY: `pin.port` is a validated `PINx` register address.
    unsafe { read(pin.port) & pin.mask != 0 }
}

/// Returns `true` when the pin is configured as an output.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
#[must_use]
pub unsafe fn is_output(pin: Pin) -> bool {
    // SAFETY: `pin.port + 1` is the matching `DDRx` register address.
    unsafe { read(pin.port + 1) & pin.mask != 0 }
}

/// Toggles a pin through the `PINx` write-one-to-toggle register.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
pub unsafe fn toggle(pin: Pin) {
    // SAFETY: writing a one to `PINx` toggles only this pin's `PORTx` bit.
    unsafe { write(pin.port, pin.mask) }
}

/// Reads a volatile byte register.
///
/// # Safety
///
/// `address` must be a valid data-space register.
#[inline]
unsafe fn read(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
///
/// # Safety
///
/// `address` must be a valid, writable data-space register.
#[inline]
unsafe fn write(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}
