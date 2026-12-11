//! General-purpose input and output with exclusive ownership.

use una_hal::gpio;

use crate::{Error, Result};

/// Creates a group of [`Pin`](crate::gpio::Pin) values with compile-time
/// checked board numbers.
///
/// Each entry is `(number, mode)`. The result is an array, so it can be
/// destructured directly. The pin numbers must be constant expressions.
///
/// ```ignore
/// # use una_core::gpio::Mode;
/// # use una_core::pins;
/// let [led, button] = pins![
///     (13, Mode::Output),
///     (2, Mode::InputPullup),
/// ];
/// ```
#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[macro_export]
macro_rules! pins {
    ($(($number:expr, $mode:expr)),+ $(,)?) => {{
        [$( $crate::pin!($number, $mode) ),+]
    }};
}

/// Creates a [`Pin`](crate::gpio::Pin) and rejects an invalid pin number at
/// compile time.
///
/// The pin number must be a constant expression. The macro expands to
/// [`Pin::new`](crate::gpio::Pin::new) and panics if the pin is already owned.
/// Use `Pin::new` directly when a fallible runtime path is required.
///
/// ```ignore
/// # use una_core::gpio::Mode;
/// # use una_core::pin;
/// let led = pin!(13, Mode::Output);
/// # let _ = led;
/// ```
#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[macro_export]
macro_rules! pin {
    ($number:expr, $mode:expr) => {{
        const _: () = assert!(
            $crate::gpio::Pin::is_valid($number),
            "una: pin number does not exist on the selected MCU"
        );

        match $crate::gpio::Pin::new($number, $mode) {
            ::core::result::Result::Ok(pin) => pin,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}

/// Number of pins on the selected board.
#[cfg(feature = "pin-ownership")]
const PIN_COUNT: usize = gpio::PIN_COUNT as usize;

/// One bit per claimed pin.
#[cfg(feature = "pin-ownership")]
static mut OWNED: [u8; PIN_COUNT.div_ceil(8)] = [0; PIN_COUNT.div_ceil(8)];

/// The electrical mode of a pin.
///
/// AVR has no internal pull-down and no dedicated open-drain driver. Requesting
/// [`Mode::InputPulldown`] returns [`Error::UnsupportedMode`]. Open-drain modes
/// are provided by switching the pin between output-low and high-impedance,
/// which is electrically equivalent when an external or internal pull-up is
/// present.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Mode {
    /// High-impedance input.
    Input,
    /// Push-pull output that starts low.
    Output,
    /// Input with the internal pull-up enabled.
    InputPullup,
    /// Input with an internal pull-down.
    ///
    /// Not available on AVR; configuring this mode returns
    /// [`Error::UnsupportedMode`].
    InputPulldown,
    /// Analog input with the digital input buffer disabled.
    ///
    /// Available when the `adc` feature is enabled and the pin has an ADC
    /// channel.
    Analog,
    /// Open-drain output released high, driven low.
    OutputOpenDrain,
    /// Open-drain output released high through the internal pull-up.
    OutputOpenDrainPullup,
}

impl Mode {
    /// Returns the low-level configuration.
    #[inline]
    const fn config(self) -> gpio::Config {
        match self {
            Self::Input => gpio::Config::Input,
            Self::Output => gpio::Config::Output,
            Self::InputPullup => gpio::Config::InputPullup,
            Self::InputPulldown => gpio::Config::InputPulldown,
            Self::Analog => gpio::Config::Analog,
            Self::OutputOpenDrain => gpio::Config::OutputOpenDrain,
            Self::OutputOpenDrainPullup => gpio::Config::OutputOpenDrainPullup,
        }
    }

    /// Returns `true` for the open-drain modes.
    #[inline]
    const fn is_open_drain(self) -> bool {
        matches!(self, Self::OutputOpenDrain | Self::OutputOpenDrainPullup)
    }

    /// Returns `true` when the released state should enable the pull-up.
    #[inline]
    const fn released_pullup(self) -> bool {
        matches!(self, Self::OutputOpenDrainPullup)
    }
}

/// A uniquely owned GPIO pin.
#[derive(Debug)]
pub struct Pin {
    hw: gpio::Pin,
    mode: Mode,
}

impl Pin {
    /// Returns `true` when `number` exists on the selected MCU.
    ///
    /// This is a `const fn`, so the [`pin!`](crate::pin) macro can reject an
    /// invalid pin number at compile time.
    #[must_use]
    pub const fn is_valid(number: u8) -> bool {
        gpio::map(number).is_some()
    }

    /// Claims `number` and configures it as `mode`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPin`] for an unknown pin number,
    /// [`Error::PinInUse`] when another handle owns the pin, and
    /// [`Error::UnsupportedMode`] when the mode is unavailable on the selected
    /// device.
    #[inline]
    pub fn new(number: u8, mode: Mode) -> Result<Self> {
        let hw = gpio::map(number).ok_or(Error::InvalidPin)?;

        #[cfg(feature = "pin-ownership")]
        if !claim(number) {
            return Err(Error::PinInUse);
        }

        let mut pin = Self {
            hw,
            mode: Mode::Input,
        };

        pin.mode(mode)?;
        Ok(pin)
    }

    /// Drives the pin high.
    ///
    /// For open-drain modes this releases the pin; a pull-up is enabled for
    /// [`Mode::OutputOpenDrainPullup`]. Do not call this in [`Mode::Analog`];
    /// use a digital mode first.
    #[inline]
    pub fn high(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe {
            if self.mode.is_open_drain() {
                gpio::release(self.hw, self.mode.released_pullup());
            } else {
                gpio::write_pin(self.hw, true);
            }
        }
    }

    /// Drives the pin low.
    ///
    /// For open-drain modes this actively pulls the line low. Do not call this
    /// in [`Mode::Analog`]; use a digital mode first.
    #[inline]
    pub fn low(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe {
            if self.mode.is_open_drain() {
                gpio::drive_low(self.hw);
            } else {
                gpio::write_pin(self.hw, false);
            }
        }
    }

    /// Inverts the pin.
    ///
    /// Push-pull and input modes use the atomic `PINx` toggle register.
    /// Open-drain modes switch between driven-low and released-high. Do not
    /// use this in [`Mode::Analog`].
    #[inline]
    pub fn toggle(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe {
            if self.mode.is_open_drain() {
                if gpio::is_output(self.hw) {
                    gpio::release(self.hw, self.mode.released_pullup());
                } else {
                    gpio::drive_low(self.hw);
                }
            } else {
                gpio::toggle(self.hw);
            }
        }
    }

    /// Drives the pin high or low.
    #[inline]
    pub fn write(&mut self, high: bool) {
        if high {
            self.high();
        } else {
            self.low();
        }
    }

    /// Writes a logic level without entering a critical section.
    ///
    /// The pin mode is not changed; configure it as an output first.
    ///
    /// # Safety
    ///
    /// The caller must guarantee that no interrupt or other code writes to the
    /// same port while this call runs. Prefer [`Pin::write`] unless the pin is
    /// known to be the only writer of its port.
    #[inline]
    pub unsafe fn write_unchecked(&mut self, high: bool) {
        // SAFETY: forwarded from the caller.
        unsafe { gpio::write_pin_unchecked(self.hw, high) };
    }

    /// Reads the pin level.
    #[inline]
    #[must_use]
    pub fn read(&self) -> bool {
        // SAFETY: this handle owns the pin; reads are side-effect free.
        unsafe { gpio::read_pin(self.hw) }
    }

    /// Changes the electrical mode.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] for modes the selected device cannot
    /// implement, such as an internal pull-down on AVR. The previous mode stays
    /// active in that case.
    #[inline]
    pub fn mode(&mut self, mode: Mode) -> Result<()> {
        let config = mode.config();

        // SAFETY: this handle owns the pin.
        let supported = unsafe { gpio::configure(self.hw, config) };

        if !supported {
            return Err(Error::UnsupportedMode);
        }

        self.mode = mode;
        Ok(())
    }

    /// Returns the last mode applied through this handle.
    #[inline]
    #[must_use]
    pub const fn get_mode(&self) -> Mode {
        self.mode
    }

    /// Returns the board pin number.
    #[inline]
    #[must_use]
    pub const fn number(&self) -> u8 {
        self.hw.number
    }
}

#[cfg(feature = "pin-ownership")]
impl Drop for Pin {
    fn drop(&mut self) {
        release(self.hw.number);
    }
}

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
/// use una::{Mode, StaticPin};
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
        "una: pin number does not exist on the selected MCU"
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

    /// Toggles the pin through the atomic `PINx` register.
    #[inline]
    pub fn toggle(&mut self) {
        self.pin.toggle();
    }

    /// Reads the pin level.
    #[inline]
    #[must_use]
    pub fn read(&self) -> bool {
        self.pin.read()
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

    /// Applies a mode.
    ///
    /// # Errors
    ///
    /// See [`Pin::mode`].
    #[inline]
    pub fn mode(&mut self, mode: Mode) -> Result<()> {
        self.pin.mode(mode)
    }

    /// Returns the board pin number.
    #[inline]
    #[must_use]
    pub const fn number(&self) -> u8 {
        self.pin.number()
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

/// Claims a pin in the ownership bitmap.
#[cfg(feature = "pin-ownership")]
#[inline]
fn claim(number: u8) -> bool {
    let byte = number as usize / 8;
    let flag = 1u8 << (number % 8);

    una_hal::irq::free(|| {
        // SAFETY: the bitmap is only accessed inside critical sections.
        unsafe {
            if OWNED[byte] & flag != 0 {
                false
            } else {
                OWNED[byte] |= flag;
                true
            }
        }
    })
}

/// Releases a pin from the ownership bitmap.
#[cfg(feature = "pin-ownership")]
#[inline]
fn release(number: u8) {
    let byte = number as usize / 8;
    let flag = 1u8 << (number % 8);

    una_hal::irq::free(|| {
        // SAFETY: the bitmap is only accessed inside critical sections.
        unsafe { OWNED[byte] &= !flag }
    });
}
