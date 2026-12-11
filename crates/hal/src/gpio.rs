//! General-purpose input and output.
//!
//! Pins use their Arduino-style numbers on both supported MCUs. Ownership is
//! tracked in a compact bitmap so that two drivers cannot drive the same pin:
//! [`Pin::new`] claims a bit and [`Drop`] releases it again.
//!
//! Register accesses are raw and volatile. `PINx` is the base address, `DDRx`
//! is one byte above it and `PORTx` two bytes above it, as described by the
//! AVR data sheet. Read-modify-write sequences run inside
//! [`crate::interrupts::free`] so an interrupt handler that touches the same
//! port cannot lose bits. `toggle` instead writes the `PINx` toggle register,
//! which is atomic in hardware and needs no critical section.
//!
//! AVR has no pull-down or open-drain mode, so only [`Mode::Input`],
//! [`Mode::Output`] and [`Mode::InputPullup`] exist.

use una_core::{Error, Result};

use crate::interrupts;

/// The number of Arduino-style pins on the selected MCU.
#[cfg(feature = "atmega328p")]
const PIN_COUNT: usize = 20;

/// The number of Arduino-style pins on the selected MCU.
#[cfg(feature = "atmega2560")]
const PIN_COUNT: usize = 70;

/// One bit per pin, set while the pin is owned.
static mut OWNED: [u8; (PIN_COUNT + 7) / 8] = [0; (PIN_COUNT + 7) / 8];

#[cfg(feature = "atmega328p")]
const PIN_B: u16 = 0x23;
#[cfg(feature = "atmega328p")]
const PIN_C: u16 = 0x26;
#[cfg(feature = "atmega328p")]
const PIN_D: u16 = 0x29;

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

/// The electrical mode of a pin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Mode {
    /// High-impedance input.
    Input,
    /// Push-pull output that starts low.
    Output,
    /// Input with the internal pull-up enabled.
    InputPullup,
}

/// A uniquely owned GPIO pin.
///
/// The pin is not `Copy` or `Clone`. Dropping it releases the pin so another
/// driver can claim it, but it leaves the electrical configuration unchanged.
#[derive(Debug)]
pub struct Pin {
    /// Address of the port's `PINx` register.
    port: u16,
    /// Bit mask of the pin inside the port.
    mask: u8,
    /// Arduino-style pin number.
    number: u8,
    /// Last mode applied through this handle.
    mode: Mode,
}

impl Pin {
    /// Claims `number` and configures it as `mode`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPin`] when the number does not exist on the
    /// selected MCU and [`Error::PinInUse`] when another [`Pin`] already owns
    /// it.
    pub fn new(number: u8, mode: Mode) -> Result<Self> {
        let (port, bit) = map_pin(number).ok_or(Error::InvalidPin)?;
        let mask = 1u8 << bit;

        let claimed = interrupts::free(|| {
            let byte = number as usize / 8;
            let flag = 1u8 << (number % 8);

            // SAFETY: the bitmap is only accessed while interrupts are
            // disabled, so these are the only accesses in flight. The index is
            // in range because `map_pin` accepted the number and owns at least
            // `PIN_COUNT` bits.
            unsafe {
                if OWNED[byte] & flag != 0 {
                    false
                } else {
                    OWNED[byte] |= flag;
                    true
                }
            }
        });

        if !claimed {
            return Err(Error::PinInUse);
        }

        let mut pin = Self {
            port,
            mask,
            number,
            mode: Mode::Input,
        };
        pin.mode(mode)?;

        Ok(pin)
    }

    /// Drives the pin high.
    ///
    /// On an input this enables the internal pull-up.
    pub fn high(&mut self) {
        let port = self.port + 2;

        interrupts::free(|| {
            // SAFETY: `PORTx` is a valid data-space register for this pin and
            // the read-modify-write runs with interrupts disabled.
            unsafe { write_reg(port, read_reg(port) | self.mask) }
        });
    }

    /// Drives the pin low.
    ///
    /// On an input this disables the internal pull-up.
    pub fn low(&mut self) {
        let port = self.port + 2;

        interrupts::free(|| {
            // SAFETY: `PORTx` is a valid data-space register for this pin and
            // the read-modify-write runs with interrupts disabled.
            unsafe { write_reg(port, read_reg(port) & !self.mask) }
        });
    }

    /// Inverts the pin.
    ///
    /// This writes a one to `PINx`, which toggles the corresponding `PORTx`
    /// bit in hardware. The operation is a single atomic store.
    pub fn toggle(&mut self) {
        // SAFETY: writing to `PINx` toggles only this pin's `PORTx` bit.
        unsafe { write_reg(self.port, self.mask) }
    }

    /// Drives the pin high or low.
    ///
    /// On an input this controls the internal pull-up instead of an output
    /// driver.
    pub fn write(&mut self, high: bool) {
        if high {
            self.high();
        } else {
            self.low();
        }
    }

    /// Returns `true` when the pin currently reads high.
    pub fn read(&self) -> bool {
        // SAFETY: `PINx` is a readable data-space register for this pin.
        unsafe { read_reg(self.port) & self.mask != 0 }
    }

    /// Changes the electrical mode.
    ///
    /// [`Mode::Output`] resets the latch so the pin starts low,
    /// [`Mode::Input`] disables the pull-up and [`Mode::InputPullup`] enables
    /// it. Every mode is supported on every AVR pin, so this currently cannot
    /// fail; the [`Result`] keeps the signature future-proof.
    pub fn mode(&mut self, mode: Mode) -> Result<()> {
        let ddr = self.port + 1;
        let port = self.port + 2;

        interrupts::free(|| {
            // SAFETY: `DDRx` and `PORTx` are valid data-space registers for
            // these pins and the read-modify-write runs with interrupts
            // disabled.
            unsafe {
                let mut ddr_value = read_reg(ddr);
                let mut port_value = read_reg(port);

                // The latch is updated before the direction for outputs so the
                // pin cannot briefly drive its old high level, and the
                // direction is updated before the latch for pull-ups so the
                // pull-up engages only after the output driver is off.
                match mode {
                    Mode::Input => {
                        ddr_value &= !self.mask;
                        port_value &= !self.mask;
                        write_reg(port, port_value);
                        write_reg(ddr, ddr_value);
                    }
                    Mode::Output => {
                        ddr_value |= self.mask;
                        port_value &= !self.mask;
                        write_reg(port, port_value);
                        write_reg(ddr, ddr_value);
                    }
                    Mode::InputPullup => {
                        ddr_value &= !self.mask;
                        port_value |= self.mask;
                        write_reg(ddr, ddr_value);
                        write_reg(port, port_value);
                    }
                }
            }
        });

        self.mode = mode;

        Ok(())
    }

    /// Returns the last mode applied through this handle.
    pub fn get_mode(&self) -> Mode {
        self.mode
    }

    /// Returns the Arduino-style pin number.
    pub fn number(&self) -> u8 {
        self.number
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        let byte = self.number as usize / 8;
        let flag = 1u8 << (self.number % 8);

        interrupts::free(|| {
            // SAFETY: the bitmap is only accessed while interrupts are
            // disabled and `byte` was validated when the pin was claimed.
            unsafe { OWNED[byte] &= !flag }
        });
    }
}

/// Reads a volatile GPIO register.
///
/// # Safety
///
/// `address` must be a valid data-space GPIO register address.
#[inline(always)]
unsafe fn read_reg(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller; volatile keeps the access observable.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile GPIO register.
///
/// # Safety
///
/// `address` must be a valid, writable data-space GPIO register address.
#[inline(always)]
unsafe fn write_reg(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller; volatile keeps the access observable.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Maps an Arduino-style pin number to its `PINx` base and bit.
#[cfg(feature = "atmega328p")]
fn map_pin(number: u8) -> Option<(u16, u8)> {
    match number {
        0..=7 => Some((PIN_D, number)),
        8..=13 => Some((PIN_B, number - 8)),
        14..=19 => Some((PIN_C, number - 14)),
        _ => None,
    }
}

/// Maps an Arduino-style pin number to its `PINx` base and bit.
#[cfg(feature = "atmega2560")]
fn map_pin(number: u8) -> Option<(u16, u8)> {
    match number {
        0 => Some((PIN_E, 0)),
        1 => Some((PIN_E, 1)),
        2 => Some((PIN_E, 4)),
        3 => Some((PIN_E, 5)),
        4 => Some((PIN_G, 5)),
        5 => Some((PIN_E, 3)),
        6 => Some((PIN_H, 3)),
        7 => Some((PIN_H, 4)),
        8 => Some((PIN_H, 5)),
        9 => Some((PIN_H, 6)),
        10..=13 => Some((PIN_B, number - 10 + 4)),
        14 => Some((PIN_J, 1)),
        15 => Some((PIN_J, 0)),
        16 => Some((PIN_H, 1)),
        17 => Some((PIN_H, 0)),
        18 => Some((PIN_D, 3)),
        19 => Some((PIN_D, 2)),
        20 => Some((PIN_D, 1)),
        21 => Some((PIN_D, 0)),
        22..=29 => Some((PIN_A, number - 22)),
        30..=37 => Some((PIN_C, 37 - number)),
        38 => Some((PIN_D, 7)),
        39 => Some((PIN_G, 2)),
        40 => Some((PIN_G, 1)),
        41 => Some((PIN_G, 0)),
        42..=49 => Some((PIN_L, 49 - number)),
        50..=53 => Some((PIN_B, 53 - number)),
        54..=61 => Some((PIN_F, number - 54)),
        62..=69 => Some((PIN_K, number - 62)),
        _ => None,
    }
}
