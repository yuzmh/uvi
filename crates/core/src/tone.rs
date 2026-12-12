//! Blocking tone generation for buzzers and small speakers.
//!
//! [`Tone`] toggles a pin at the requested frequency. It uses busy-wait delays
//! instead of a timer, so it works on every supported MCU and never conflicts
//! with PWM, servos, or the millisecond time base. The trade-off is that
//! [`Tone::play`] blocks for the duration of the note.

use crate::gpio::Pin;
use crate::{Frequency, Percent, Result, Time};

/// Semitone frequencies of the fourth octave, from C4 to B4.
const SEMITONES: [u16; 12] = [262, 277, 294, 311, 330, 349, 370, 392, 415, 440, 466, 494];

/// One note of a melody.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    /// Pitch of the note; zero is a rest.
    pub frequency: Frequency,
    /// Duration of the note.
    pub duration: Time,
}

impl Note {
    /// Builds a note from a frequency in hertz and a duration in milliseconds.
    #[inline]
    #[must_use]
    pub const fn new(hz: u32, ms: u32) -> Self {
        Self {
            frequency: Frequency::from_hz(hz),
            duration: Time::from_ms(ms),
        }
    }

    /// Builds a silent note.
    #[inline]
    #[must_use]
    pub const fn rest(ms: u32) -> Self {
        Self {
            frequency: Frequency::from_hz(0),
            duration: Time::from_ms(ms),
        }
    }
}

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

use crate::arith::divmod_u32;

/// A blocking square-wave generator on one pin.
#[derive(Debug)]
pub struct Tone {
    pin: Pin,
}

impl Tone {
    /// Claims the pin and drives it low.
    #[must_use]
    pub fn new(pin: impl Into<Pin>) -> Self {
        let mut pin = pin.into();
        pin.output();

        Self { pin }
    }

    /// Plays `frequency` for `duration`, then leaves the pin low.
    ///
    /// A zero frequency is a rest. The call blocks and leaves interrupts
    /// enabled, so serial reception and the millisecond counter keep working.
    pub fn play(&mut self, frequency: Frequency, duration: Time) {
        let total = duration.as_us();

        if total == 0 {
            return;
        }

        let hz = frequency.as_hz();

        if hz == 0 {
            uvi_hal::delay::delay_us(total);
            return;
        }

        let (period, _) = divmod_u32(1_000_000, hz.min(20_000));
        let period = period.max(2);
        let half = period / 2;
        let remainder = period - half;
        let (cycles, tail) = divmod_u32(total, period);

        for _ in 0..cycles {
            self.pin.high();
            uvi_hal::delay::delay_us(half);
            self.pin.low();
            uvi_hal::delay::delay_us(remainder);
        }

        if tail > 0 {
            let on = tail.min(half);

            self.pin.high();
            uvi_hal::delay::delay_us(on);
            self.pin.low();

            if tail > on {
                uvi_hal::delay::delay_us(tail - on);
            }
        }
    }

    /// Plays one [`Note`].
    #[inline]
    pub fn play_note(&mut self, note: Note) {
        self.play(note.frequency, note.duration);
    }

    /// Plays every note in order.
    pub fn play_melody(&mut self, notes: &[Note]) {
        for note in notes {
            self.play_note(*note);
        }
    }

    /// Drives the pin low.
    #[inline]
    pub fn stop(&mut self) {
        self.pin.low();
    }

    /// Returns the pin, releasing the buzzer.
    #[cfg(feature = "pin-ownership")]
    #[inline]
    #[must_use]
    pub fn into_pin(self) -> Pin {
        self.pin
    }

    /// Returns the pin, releasing the buzzer.
    #[cfg(not(feature = "pin-ownership"))]
    #[inline]
    #[must_use]
    pub const fn into_pin(self) -> Pin {
        self.pin
    }
}

/// A non-blocking square-wave generator driven by a PWM timer channel.
///
/// The pin must be a PWM-capable output. The first tone on a timer claims the
/// timer at the requested frequency; another channel on the same timer must use
/// the same frequency. Use [`PwmTone::stop`] to silence the output without
/// releasing the timer.
#[cfg(feature = "pwm")]
#[derive(Debug)]
pub struct PwmTone {
    pwm: crate::pwm::Pwm,
}

#[cfg(feature = "pwm")]
impl PwmTone {
    /// Claims a PWM-capable pin and starts a 50% duty cycle square wave.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::InvalidPin`] when the pin has no PWM channel,
    /// [`crate::Error::InvalidFrequency`] when the timer cannot generate the
    /// frequency, and [`crate::Error::Conflict`] when another channel owns the
    /// timer at a different frequency.
    pub fn new(pin: impl Into<Pin>, frequency: Frequency) -> Result<Self> {
        let mut pwm = crate::pwm::Pwm::new(pin, frequency)?;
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
