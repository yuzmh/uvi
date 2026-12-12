//! General-purpose input and output with exclusive ownership.

use uvi_hal::gpio;

use crate::{Error, Result};

mod staticpin;

pub use staticpin::StaticPin;

/// Creates a group of [`StaticPin`] values with compile-time checked board
/// numbers.
///
/// Each entry is `(number, mode)`. The result is a tuple, so pins with
/// different types can be grouped and destructured directly. The pin numbers
/// must be constant expressions.
///
/// ```ignore
/// # use uvi_core::gpio::Mode;
/// # use uvi_core::pins;
/// let (led, button) = pins![
///     (13, Mode::Output),
///     (2, Mode::InputPullup),
/// ];
/// ```
#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[macro_export]
macro_rules! pins {
    ($(($number:expr, $mode:expr)),+ $(,)?) => {
        ( $( $crate::pin!($number, $mode) ),+ , )
    };
}

/// Creates a [`StaticPin`] and rejects an invalid pin number at compile time.
///
/// The pin number must be a constant expression. The macro panics if the pin
/// is already owned. Use [`StaticPin::claim`] directly when a fallible path is
/// required.
///
/// ```ignore
/// # use uvi_core::gpio::Mode;
/// # use uvi_core::pin;
/// let led = pin!(13, Mode::Output);
/// # let _ = led;
/// ```
#[cfg(all(feature = "gpio", target_arch = "avr"))]
#[macro_export]
macro_rules! pin {
    ($number:expr, $mode:expr) => {{
        match $crate::gpio::StaticPin::<{ $number }>::claim($mode) {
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

    /// Configures the pin as a push-pull output driven low.
    ///
    /// This is the infallible fast path used by the drivers; the generic
    /// [`Pin::mode`] remains available for the other electrical modes.
    #[inline]
    pub fn output(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe { gpio::output(self.hw) };
        self.mode = Mode::Output;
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

    /// Returns the low-level hardware mapping.
    #[cfg(feature = "servo")]
    #[inline]
    #[must_use]
    pub(crate) const fn hardware(&self) -> gpio::Pin {
        self.hw
    }
}

/// Operations shared by runtime and compile-time pins.
///
/// This is the backend used by [`InputPin`] and [`OutputPin`]. Implementing it
/// for a custom pin type keeps the typed wrappers usable without falling back to
/// the runtime [`Pin`] path.
pub trait PinOps {
    /// Drives the pin high.
    fn high(&mut self);
    /// Drives the pin low.
    fn low(&mut self);
    /// Inverts the pin.
    fn toggle(&mut self);
    /// Writes a logic level.
    fn write(&mut self, high: bool);
    /// Reads the pin level.
    fn read(&self) -> bool;
    /// Configures the pin as a push-pull output driven low.
    fn set_output(&mut self);
    /// Configures the pin as an input.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] when the input mode cannot be set.
    fn set_input(&mut self, pullup: bool) -> Result<()>;
    /// Returns the runtime handle, releasing any compile-time information.
    fn into_pin(self) -> Pin;
}

impl PinOps for Pin {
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
        self.write(high);
    }

    #[inline]
    fn read(&self) -> bool {
        self.read()
    }

    #[inline]
    fn set_output(&mut self) {
        self.output();
    }

    #[inline]
    fn set_input(&mut self, pullup: bool) -> Result<()> {
        self.mode(if pullup {
            Mode::InputPullup
        } else {
            Mode::Input
        })
    }

    #[inline]
    fn into_pin(self) -> Pin {
        self
    }
}

#[cfg(feature = "pin-ownership")]
impl Drop for Pin {
    fn drop(&mut self) {
        release(self.hw.number);
    }
}

/// A pin constrained to input mode.
///
/// The type prevents accidentally driving an input. `P` is the pin backend:
/// [`Pin`] for runtime handles or [`StaticPin`] for compile-time boards.
#[derive(Debug)]
pub struct InputPin<P: PinOps = Pin> {
    pin: P,
}

impl<P: PinOps> InputPin<P> {
    /// Configures a pin as a floating input.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] when the input mode cannot be set.
    #[inline]
    pub fn new(mut pin: P) -> Result<Self> {
        pin.set_input(false)?;
        Ok(Self { pin })
    }

    /// Configures a pin as an input with the internal pull-up.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] when the input mode cannot be set.
    #[inline]
    pub fn pullup(mut pin: P) -> Result<Self> {
        pin.set_input(true)?;
        Ok(Self { pin })
    }

    /// Reads the pin level.
    #[inline]
    #[must_use]
    pub fn read(&self) -> bool {
        self.pin.read()
    }

    /// Returns `true` when the pin is high.
    #[inline]
    #[must_use]
    pub fn is_high(&self) -> bool {
        self.read()
    }

    /// Returns `true` when the pin is low.
    #[inline]
    #[must_use]
    pub fn is_low(&self) -> bool {
        !self.read()
    }

    /// Returns the pin as a push-pull output.
    #[inline]
    #[must_use]
    pub fn into_output(self) -> OutputPin<P> {
        OutputPin::new(self.pin)
    }

    /// Returns the underlying pin.
    #[inline]
    #[must_use]
    pub fn into_pin(self) -> P {
        self.pin
    }
}

impl<P: PinOps> From<InputPin<P>> for Pin {
    #[inline]
    fn from(pin: InputPin<P>) -> Self {
        pin.pin.into_pin()
    }
}

/// A pin constrained to push-pull output mode.
///
/// The type prevents changing the direction accidentally. `P` is the pin
/// backend: [`Pin`] for runtime handles or [`StaticPin`] for compile-time
/// boards.
#[derive(Debug)]
pub struct OutputPin<P: PinOps = Pin> {
    pin: P,
}

impl<P: PinOps> OutputPin<P> {
    /// Configures a pin as a push-pull output driven low.
    #[inline]
    #[must_use]
    pub fn new(mut pin: P) -> Self {
        pin.set_output();
        Self { pin }
    }

    /// Drives the pin high.
    #[inline]
    pub fn high(&mut self) {
        self.pin.high();
    }

    /// Drives the pin low.
    #[inline]
    pub fn low(&mut self) {
        self.pin.low();
    }

    /// Writes a logic level.
    #[inline]
    pub fn write(&mut self, high: bool) {
        self.pin.write(high);
    }

    /// Inverts the pin.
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

    /// Returns the pin as a floating input.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] when the input mode cannot be set.
    #[inline]
    pub fn into_input(self) -> Result<InputPin<P>> {
        InputPin::new(self.pin)
    }

    /// Returns the pin as an input with the internal pull-up.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnsupportedMode`] when the input mode cannot be set.
    #[inline]
    pub fn into_input_pullup(self) -> Result<InputPin<P>> {
        InputPin::pullup(self.pin)
    }

    /// Returns the underlying pin.
    #[inline]
    #[must_use]
    pub fn into_pin(self) -> P {
        self.pin
    }
}

impl<P: PinOps> From<OutputPin<P>> for Pin {
    #[inline]
    fn from(pin: OutputPin<P>) -> Self {
        pin.pin.into_pin()
    }
}

/// Claims a pin in the ownership bitmap.
#[cfg(feature = "pin-ownership")]
#[inline]
fn claim(number: u8) -> bool {
    let byte = number as usize / 8;
    let flag = 1u8 << (number % 8);

    uvi_hal::irq::free(|| {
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

    uvi_hal::irq::free(|| {
        // SAFETY: the bitmap is only accessed inside critical sections.
        unsafe { OWNED[byte] &= !flag }
    });
}
