//! General-purpose input and output with exclusive ownership.

use una_hal::gpio;

use crate::{Error, Result};

/// Number of pins on the selected board.
const PIN_COUNT: usize = gpio::PIN_COUNT as usize;

/// One bit per claimed pin.
static mut OWNED: [u8; PIN_COUNT.div_ceil(8)] = [0; PIN_COUNT.div_ceil(8)];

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
#[derive(Debug)]
pub struct Pin {
    hw: gpio::Pin,
    number: u8,
    mode: Mode,
}

impl Pin {
    /// Claims `number` and configures it as `mode`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPin`] for an unknown pin number and
    /// [`Error::PinInUse`] when another handle owns the pin.
    pub fn new(number: u8, mode: Mode) -> Result<Self> {
        let hw = gpio::map(number).ok_or(Error::InvalidPin)?;

        if !claim(number) {
            return Err(Error::PinInUse);
        }

        let mut pin = Self {
            hw,
            number,
            mode: Mode::Input,
        };

        pin.mode(mode)?;
        Ok(pin)
    }

    /// Drives the pin high.
    #[inline]
    pub fn high(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe { gpio::write_pin(self.hw, true) }
    }

    /// Drives the pin low.
    #[inline]
    pub fn low(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe { gpio::write_pin(self.hw, false) }
    }

    /// Inverts the pin atomically.
    #[inline]
    pub fn toggle(&mut self) {
        // SAFETY: this handle owns the pin.
        unsafe { gpio::toggle(self.hw) }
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
    /// Currently infallible; the result keeps room for devices that cannot
    /// support every mode.
    #[inline]
    pub fn mode(&mut self, mode: Mode) -> Result<()> {
        let (output, pullup) = match mode {
            Mode::Input => (false, false),
            Mode::Output => (true, false),
            Mode::InputPullup => (false, true),
        };

        // SAFETY: this handle owns the pin.
        unsafe { gpio::mode(self.hw, output, pullup) }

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
        self.number
    }
}

impl Drop for Pin {
    fn drop(&mut self) {
        release(self.number);
    }
}

/// Claims a pin in the ownership bitmap.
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
fn release(number: u8) {
    let byte = number as usize / 8;
    let flag = 1u8 << (number % 8);

    una_hal::irq::free(|| {
        // SAFETY: the bitmap is only accessed inside critical sections.
        unsafe { OWNED[byte] &= !flag }
    });
}
