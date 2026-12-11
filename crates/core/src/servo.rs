//! Multi-channel servo controller.
//!
//! A servo expects a 1–2 ms pulse every 20 ms. Sending one pulse per timer
//! period would restrict the resolution on an 8-bit timer, so the bank
//! schedules the pulses sequentially: one 16-bit timer provides the frame
//! period and a second compare channel ends each pulse in turn. With the
//! default eight channels the maximum total pulse time is exactly one frame.
//!
//! The bank owns Timer1, so it conflicts with a [`Pwm`](crate::pwm) channel on
//! Timer1, with [`HwTimer`](crate::timer::HwTimer), and with the other timer
//! users. The conflict is reported as [`Error::Conflict`].
//!
//! The `ATtiny85` only has an 8-bit Timer1 and does not support this module; the
//! `servo` feature is rejected at compile time on that part.

use una_hal::gpio;

use crate::gpio::{Mode, Pin};
use crate::{Error, Percent, Result};

use crate::servo_bank as bank;

/// Number of servo channels the bank can drive.
pub const SERVO_CHANNELS: usize = 8;

/// Lowest pulse the driver accepts, in microseconds.
const MIN_PULSE_US: u16 = 100;

/// Highest pulse the driver accepts, in microseconds.
const MAX_PULSE_US: u16 = 10_000;

/// One servo output.
///
/// The handle owns the pin. Dropping the last handle stops the timer and
/// releases it for other drivers.
#[derive(Debug)]
pub struct Servo {
    pin: Pin,
    slot: u8,
    width_us: u16,
    min_us: u16,
    max_us: u16,
}

impl Servo {
    /// Claims `pin` and adds it to the bank.
    ///
    /// The first servo configures Timer1; later servos share it. The pin starts
    /// with a 1500 µs pulse.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Conflict`] when Timer1 is already owned by another
    /// driver or when all channels are in use, and [`Error::Unsupported`] when
    /// the selected MCU cannot generate the frame period.
    pub fn new(mut pin: Pin) -> Result<Self> {
        if !bank::supported() {
            return Err(Error::Unsupported);
        }

        pin.mode(Mode::Output)?;
        pin.low();

        let hw = gpio::map(pin.number()).ok_or(Error::InvalidPin)?;
        let slot = bank::add(hw)?;

        Ok(Self {
            pin,
            slot,
            width_us: 1_500,
            min_us: 500,
            max_us: 2_500,
        })
    }

    /// Sets the pulse width in microseconds.
    ///
    /// Zero detaches the channel: the pin stays low and no pulse is sent.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] above 10 000 µs.
    pub fn write_us(&mut self, us: u16) -> Result<()> {
        if us > MAX_PULSE_US {
            return Err(Error::OutOfRange);
        }

        bank::set_width(self.slot, bank::width_ticks(us));
        self.width_us = us;
        Ok(())
    }

    /// Sets the pulse width from an angle in degrees.
    ///
    /// The angle is mapped linearly from 0–180° onto the configured pulse
    /// range, 500–2500 µs by default.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] outside 0–180°.
    pub fn write_degrees(&mut self, degrees: i16) -> Result<()> {
        if !(0..=180).contains(&degrees) {
            return Err(Error::OutOfRange);
        }

        if degrees == 180 {
            return self.write_us(self.max_us);
        }

        // 182 / 32768 approximates 1 / 180 to better than 0.01 %.
        let span = u32::from(self.max_us - self.min_us);
        let offset = (span * u32::try_from(degrees).unwrap_or(0) * 182) >> 15;
        let width = u16::try_from(u32::from(self.min_us) + offset).unwrap_or(self.max_us);

        self.write_us(width)
    }

    /// Sets the pulse width from a percentage of the configured range.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the resulting pulse is out of range.
    pub fn write_percent(&mut self, percent: Percent) -> Result<()> {
        let percent = percent.as_percent();

        if percent == 100 {
            return self.write_us(self.max_us);
        }

        // 655 / 65536 approximates 1 / 100 to better than 0.01 %.
        let span = u32::from(self.max_us - self.min_us);
        let offset = (span * u32::from(percent) * 655) >> 16;
        let width = u16::try_from(u32::from(self.min_us) + offset).unwrap_or(self.max_us);

        self.write_us(width)
    }

    /// Changes the pulse range used by [`Servo::write_degrees`] and
    /// [`Servo::write_percent`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] when the range is empty or outside
    /// 100–10 000 µs.
    pub const fn set_range(&mut self, min_us: u16, max_us: u16) -> Result<()> {
        if min_us >= max_us || min_us < MIN_PULSE_US || max_us > MAX_PULSE_US {
            return Err(Error::InvalidArgument);
        }

        self.min_us = min_us;
        self.max_us = max_us;
        Ok(())
    }

    /// Returns the last pulse width set through this handle.
    #[inline]
    #[must_use]
    pub const fn width_us(&self) -> u16 {
        self.width_us
    }

    /// Returns the board pin number.
    #[inline]
    #[must_use]
    pub const fn number(&self) -> u8 {
        self.pin.number()
    }
}

impl Drop for Servo {
    fn drop(&mut self) {
        bank::remove(self.slot);
    }
}
