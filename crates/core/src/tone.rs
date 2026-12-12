//! Non-blocking tone generation through a PWM channel.
//!
//! [`Tone`] drives a PWM-capable pin at 50% duty. Changing the frequency,
//! starting, and stopping never block: the timer runs in the background.

use crate::gpio::Pin;
use crate::pwm::Pwm;
use crate::{Frequency, Percent, Result};

/// Semitone frequencies of the fourth octave, from C4 to B4.
const SEMITONES: [u16; 12] = [262, 277, 294, 311, 330, 349, 370, 392, 415, 440, 466, 494];

/// Returns the frequency of a MIDI note number.
///
/// MIDI note 69 is A4 at 440 Hz; note 60 is C4. Values are rounded to whole
/// hertz, which is enough for a buzzer.
#[inline]
#[must_use]
pub fn midi(note: u8) -> Frequency {
    let relative = i16::from(note) - 60;
    let octave = relative.div_euclid(12);
    let semitone = usize::try_from(relative.rem_euclid(12)).unwrap_or(0);
    let base = u32::from(SEMITONES[semitone]);

    let hz = if octave >= 0 {
        let shift = u32::try_from(octave).unwrap_or(0);
        base << shift
    } else {
        let shift = u32::try_from(-octave).unwrap_or(0);
        base >> shift
    };

    Frequency::from_hz(hz.max(1))
}

/// A non-blocking square-wave generator on a PWM-capable pin.
///
/// The first tone on a timer claims the timer at the requested frequency;
/// another channel on the same timer must use the same frequency. Use
/// [`Tone::stop`] to silence the output without releasing the timer.
#[derive(Debug)]
pub struct Tone {
    pwm: Pwm,
}

impl Tone {
    /// Claims a PWM-capable pin and starts a 50% duty cycle square wave.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::InvalidPin`] when the pin has no PWM channel,
    /// [`crate::Error::InvalidFrequency`] when the timer cannot generate the
    /// frequency, and [`crate::Error::Conflict`] when another channel owns the
    /// timer at a different frequency.
    pub fn new(pin: impl Into<Pin>, frequency: Frequency) -> Result<Self> {
        let mut pwm = Pwm::new(pin, frequency)?;
        pwm.duty(Percent::new(50));
        pwm.start();

        Ok(Self { pwm })
    }

    /// Changes the output frequency.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::Conflict`] when another live channel shares the
    /// timer, and [`crate::Error::InvalidFrequency`] when the request is out of
    /// range. The previous frequency stays active on error.
    pub fn frequency(&mut self, frequency: Frequency) -> Result<()> {
        self.pwm.freq(frequency)
    }

    /// Returns the actual timer frequency.
    #[must_use]
    pub const fn get_freq(&self) -> Frequency {
        self.pwm.get_freq()
    }

    /// Starts or resumes the output.
    pub fn start(&mut self) {
        self.pwm.start();
    }

    /// Stops the output without releasing the timer.
    pub fn stop(&mut self) {
        self.pwm.stop();
    }
}
