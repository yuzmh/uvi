//! Blocking analog input with exclusive pin ownership.

use uvi_hal::adc as hw;

use crate::gpio::{Mode, Pin};
use crate::{Error, Result};

/// A blocking single-ended analog input.
///
/// The pin is configured as a plain input without a pull-up and stays owned by
/// the driver for its whole lifetime, so no other driver can claim it. The
/// converter uses `AVcc` as its reference and returns a right-adjusted 10-bit
/// sample.
///
/// Each [`Adc`] may live on a different channel, but the converter itself is
/// shared: [`Adc::read`] selects the channel again before every conversion.
#[derive(Debug)]
pub struct Adc {
    _pin: Pin,
    channel: u8,
}

impl Adc {
    /// Claims an analog-capable pin and prepares the converter.
    ///
    /// One dummy conversion is run so the first call to [`Adc::read`] returns a
    /// settled sample.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPin`] when the pin has no ADC channel on the
    /// selected MCU.
    pub fn new(pin: impl Into<Pin>) -> Result<Self> {
        let mut pin = pin.into();
        let channel = hw::map(pin.number()).ok_or(Error::InvalidPin)?;

        pin.mode(Mode::Analog)?;

        hw::init();
        hw::select(channel);
        // Discard the first conversion after enabling the converter.
        let _ = hw::read();

        Ok(Self { _pin: pin, channel })
    }

    /// Performs a blocking conversion on the owned pin.
    ///
    /// The returned value is a right-adjusted 10-bit sample in `0..=1023`
    /// relative to the `AVcc` reference. The call waits for the hardware and
    /// does not time out.
    #[must_use]
    #[inline]
    pub fn read(&mut self) -> u16 {
        hw::select(self.channel);
        hw::read()
    }

    /// Starts a conversion without waiting for the result.
    ///
    /// Poll [`Adc::is_ready`] and then call [`Adc::read_started`] to collect the
    /// sample. This lets the main loop do useful work during the roughly 100 µs
    /// conversion instead of busy-waiting.
    #[inline]
    pub fn start(&mut self) {
        hw::select(self.channel);
        hw::start();
    }

    /// Returns `true` when a conversion started by [`Adc::start`] is finished.
    #[inline]
    #[must_use]
    pub fn is_ready(&self) -> bool {
        hw::ready()
    }

    /// Reads the sample of a finished conversion, or `None` while it is busy.
    ///
    /// Call [`Adc::start`] first.
    #[inline]
    pub fn read_started(&mut self) -> Option<u16> {
        if hw::ready() {
            Some(hw::read_now())
        } else {
            None
        }
    }

    /// Returns the resolution of the converter in bits.
    ///
    /// This is always 10 for the integrated AVR converter.
    #[must_use]
    #[inline]
    pub const fn resolution(&self) -> u8 {
        10
    }
}
