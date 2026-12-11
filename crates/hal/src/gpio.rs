//! Raw GPIO register operations and board pin metadata.

use crate::irq;

/// The selected MCU's pin count.
pub const PIN_COUNT: u8 = crate::mcu::pin_count();

/// The address of a pin's `PINx` register and its bit mask.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pin {
    /// Data-space address of `PINx`.
    pub port: u16,
    /// One-hot mask inside the port.
    pub mask: u8,
    /// Board pin number.
    pub number: u8,
}

/// Maps a board pin number to its register location.
#[must_use]
pub const fn map(number: u8) -> Option<Pin> {
    match crate::mcu::pin(number) {
        Some(pin) => Some(Pin {
            port: pin.reg,
            mask: pin.mask,
            number,
        }),
        None => None,
    }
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

/// Configures a pin as a push-pull output driven low.
///
/// # Safety
///
/// The caller must own the pin and ensure no other driver accesses its port.
#[inline]
pub unsafe fn output(pin: Pin) {
    // SAFETY: forwarded from the caller.
    unsafe { drive_low(pin) };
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

/// Drives a pin high or low without entering a critical section.
///
/// # Safety
///
/// The caller must own the pin and guarantee that no interrupt or other code
/// modifies the same port while this function runs. Two pins of the same port
/// written concurrently can lose an update.
#[inline]
pub unsafe fn write_pin_unchecked(pin: Pin, high: bool) {
    let port = pin.port + 2;

    // SAFETY: `port` is a validated `PORTx` register and the caller excludes
    // concurrent writers.
    unsafe {
        let value = read(port);

        if high {
            write(port, value | pin.mask);
        } else {
            write(port, value & !pin.mask);
        }
    }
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
