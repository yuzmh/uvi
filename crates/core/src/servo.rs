//! Multi-channel servo controller.
//!
//! A servo expects a 1–2 ms pulse every 20 ms. Sending one pulse per timer
//! period would restrict the resolution on an 8-bit timer, so the bank
//! schedules the pulses sequentially: one 16-bit timer provides the frame
//! period and a second compare channel ends each pulse in turn. With the
//! default eight channels the maximum total pulse time is exactly one frame.
//!
//! The bank owns Timer1, so it conflicts with a [`Pwm`](crate::pwm) channel on
//! Timer1, with `HwTimer`, and with the other timer
//! users. The conflict is reported as [`Error::Conflict`].
//!
//! The `ATtiny85` only has an 8-bit Timer1 and does not support this module; the
//! `servo` feature is rejected at compile time on that part.

use una_hal::gpio;

use crate::gpio::{Mode, Pin};
use crate::{Error, Result};

use crate::servo_bank as bank;

/// Number of servo channels the bank can drive.
pub const SERVO_CHANNELS: usize = 8;

/// Highest pulse the driver accepts, in microseconds.
const MAX_PULSE_US: u16 = 10_000;

/// Pulse width used for 0°.
const MIN_ANGLE_US: u16 = 500;

/// Pulse width used for 180°.
const MAX_ANGLE_US: u16 = 2_500;

/// One servo output.
///
/// The handle owns the pin. Dropping the last handle stops the timer and
/// releases it for other drivers.
#[derive(Debug)]
pub struct Servo {
    _pin: Pin,
    slot: u8,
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

        Ok(Self { _pin: pin, slot })
    }

    /// Sets the pulse width in microseconds.
    ///
    /// Zero detaches the channel: the pin stays low and no pulse is sent. Use
    /// `write_degrees` for the common 500–2500 µs range and this method for
    /// calibrated endpoints.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] above 10 000 µs.
    pub fn write_us(&mut self, us: u16) -> Result<()> {
        if us > MAX_PULSE_US {
            return Err(Error::OutOfRange);
        }

        bank::set_width(self.slot, bank::width_ticks(us));
        Ok(())
    }

    /// Sets the pulse width from an angle in degrees.
    ///
    /// 0° maps to 500 µs and 180° maps to 2500 µs.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] outside 0–180°.
    pub fn write_degrees(&mut self, degrees: i16) -> Result<()> {
        if !(0..=180).contains(&degrees) {
            return Err(Error::OutOfRange);
        }

        if degrees == 180 {
            return self.write_us(MAX_ANGLE_US);
        }

        // 182 / 32768 approximates 1 / 180 to better than 0.01 %.
        let span = u32::from(MAX_ANGLE_US - MIN_ANGLE_US);
        let offset = (u32::try_from(degrees).unwrap_or(0) * span * 182) >> 15;
        let width = u16::try_from(u32::from(MIN_ANGLE_US) + offset).unwrap_or(MAX_ANGLE_US);

        self.write_us(width)
    }
}

impl Drop for Servo {
    fn drop(&mut self) {
        bank::remove(self.slot);
    }
}
