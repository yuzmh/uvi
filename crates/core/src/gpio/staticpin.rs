//! Compile-time resolved GPIO pins.

use core::ops::{Deref, DerefMut};

use uvi_hal::gpio;

use super::{Mode, Pin, PinOps};
use crate::Result;

/// Returns the bit index of a one-hot mask.
const fn mask_bit(mask: u8) -> u8 {
    let mut bit = 0;

    while bit < 8 {
        if mask == (1 << bit) {
            return bit;
        }

        bit += 1;
    }

    0
}

/// A pin whose board number is part of its type.
///
/// `StaticPin` moves the pin-number check to the type system and lets the
/// compiler resolve the port at compile time. On ports that live in the AVR
/// I/O space, `high` and `low` become single `sbi`/`cbi` instructions with no
/// critical section. On extended ports the normal [`Pin`] path is used.
///
/// ```ignore
/// use uvi::{Mode, StaticPin};
///
/// let mut led = StaticPin::<13>::claim(Mode::Output)?;
/// led.high();
/// ```
#[derive(Debug)]
pub struct StaticPin<const N: u8> {
    pin: Pin,
}

impl<const N: u8> StaticPin<N> {
    /// Rejects a pin number that the selected MCU does not provide.
    const VALID: () = assert!(
        Pin::is_valid(N),
        "uvi: pin number does not exist on the selected MCU"
    );

    /// Hardware mapping of the pin, resolved at compile time when possible.
    const HW: Option<gpio::Pin> = gpio::map(N);

    /// Data address of `PORTx`.
    const PORT: u16 = match Self::HW {
        Some(pin) => pin.port + 2,
        None => 0,
    };

    /// One-hot mask of the pin.
    const MASK: u8 = match Self::HW {
        Some(pin) => pin.mask,
        None => 0,
    };

    /// Bit index of the pin.
    const BIT: u8 = mask_bit(Self::MASK);

    /// `true` when `PORTx` can be addressed by `sbi`/`cbi`.
    const IO_SPACE: bool = Self::PORT >= 0x20 && Self::PORT < 0x40;

    /// I/O-space address of `PORTx`, or `0` for extended ports.
    const IO: u8 = if Self::IO_SPACE {
        (Self::PORT - 0x20).to_le_bytes()[0]
    } else {
        0
    };

    /// I/O-space address of `PINx`, or `0` for extended ports.
    const PIN_IO: u8 = Self::IO.wrapping_sub(2);

    /// Claims the pin and configures it as `mode`.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Pin::new`]; the pin number itself was
    /// validated at compile time.
    pub fn claim(mode: Mode) -> Result<Self> {
        let _: () = Self::VALID;

        Ok(Self {
            pin: Pin::new(N, mode)?,
        })
    }

    /// Drives the pin high.
    #[inline]
    pub fn high(&mut self) {
        if Self::IO_SPACE {
            // SAFETY: the I/O address and bit are compile-time constants for
            // an owned pin.
            unsafe {
                core::arch::asm!(
                    "sbi {io}, {bit}",
                    io = const Self::IO,
                    bit = const Self::BIT,
                    options(nostack)
                );
            }
        } else {
            self.pin.high();
        }
    }

    /// Drives the pin low.
    #[inline]
    pub fn low(&mut self) {
        if Self::IO_SPACE {
            // SAFETY: the I/O address and bit are compile-time constants for
            // an owned pin.
            unsafe {
                core::arch::asm!(
                    "cbi {io}, {bit}",
                    io = const Self::IO,
                    bit = const Self::BIT,
                    options(nostack)
                );
            }
        } else {
            self.pin.low();
        }
    }

    /// Writes a logic level.
    #[inline]
    pub fn write(&mut self, high: bool) {
        if high {
            self.high();
        } else {
            self.low();
        }
    }

    /// Inverts the pin.
    ///
    /// On AVR I/O-space ports this uses `sbic` plus `sbi`/`cbi`; on extended
    /// ports it falls back to the runtime toggle.
    #[inline]
    pub fn toggle(&mut self) {
        if Self::IO_SPACE {
            uvi_hal::irq::free(|| {
                // SAFETY: the pin is owned and interrupts are disabled. `sbic`
                // reads PINx, then `sbi`/`cbi` changes the same bit of PORTx.
                unsafe {
                    core::arch::asm!(
                        "sbic {pin}, {bit}",
                        "rjmp 1f",
                        "sbi {port}, {bit}",
                        "rjmp 2f",
                        "1:",
                        "cbi {port}, {bit}",
                        "2:",
                        pin = const Self::PIN_IO,
                        port = const Self::IO,
                        bit = const Self::BIT,
                        options(nostack)
                    );
                }
            });
        } else {
            self.pin.toggle();
        }
    }

    /// Releases the type-level pin as a normal [`Pin`].
    #[cfg(feature = "pin-ownership")]
    #[inline]
    #[must_use]
    pub fn into_pin(self) -> Pin {
        self.pin
    }

    /// Releases the type-level pin as a normal [`Pin`].
    #[cfg(not(feature = "pin-ownership"))]
    #[inline]
    #[must_use]
    pub const fn into_pin(self) -> Pin {
        self.pin
    }
}

impl<const N: u8> Deref for StaticPin<N> {
    type Target = Pin;

    #[inline]
    fn deref(&self) -> &Pin {
        &self.pin
    }
}

impl<const N: u8> DerefMut for StaticPin<N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Pin {
        &mut self.pin
    }
}

impl<const N: u8> From<StaticPin<N>> for Pin {
    #[inline]
    fn from(pin: StaticPin<N>) -> Self {
        pin.into_pin()
    }
}

impl<const N: u8> PinOps for StaticPin<N> {
    #[inline]
    fn high(&mut self) {
        self.high();
    }

    #[inline]
    fn low(&mut self) {
        self.low();
    }

    #[inline]
    fn toggle(&mut self) {
        self.toggle();
    }

    #[inline]
    fn write(&mut self, high: bool) {
        self.pin.write(high);
    }

    #[inline]
    fn read(&self) -> bool {
        self.pin.read()
    }

    #[inline]
    fn set_output(&mut self) {
        self.pin.output();
    }

    #[inline]
    fn set_input(&mut self, pullup: bool) -> Result<()> {
        self.pin.mode(if pullup {
            Mode::InputPullup
        } else {
            Mode::Input
        })
    }

    #[inline]
    fn into_pin(self) -> Pin {
        self.into_pin()
    }
}
