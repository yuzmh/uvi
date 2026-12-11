//! Monotonic time, software timers, and hardware timers.

use una_hal::clock::CPU_HZ;
use una_hal::timer as hw;
use una_hal::timer_alloc;

use crate::{Error, Frequency, Result};
use crate::{Schedule, Time};

/// Converts a duration to whole milliseconds, rounding up.
#[inline]
const fn to_millis(time: Time) -> u32 {
    time.as_us().saturating_add(999) / 1_000
}

/// A point in monotonic time.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Instant {
    millis: u32,
}

impl Instant {
    /// Returns the current time, starting the time base on first use.
    #[inline]
    #[must_use]
    pub fn now() -> Self {
        Self {
            millis: hw::millis(),
        }
    }

    /// Returns the elapsed time.
    #[inline]
    #[must_use]
    pub fn elapsed(&self) -> Time {
        Time::from_ms(Self::now().millis.wrapping_sub(self.millis))
    }

    /// Returns the raw millisecond timestamp.
    #[inline]
    #[must_use]
    pub const fn as_millis(&self) -> u32 {
        self.millis
    }
}

/// A non-blocking software timer with 1 ms resolution.
#[derive(Clone, Copy, Debug)]
pub struct Timer {
    schedule: Schedule,
}

impl Timer {
    /// Creates a periodic timer that first fires after `period`.
    #[inline]
    #[must_use]
    pub fn every(period: Time) -> Self {
        Self {
            schedule: Schedule::every(hw::millis(), to_millis(period)),
        }
    }

    /// Creates a one-shot timer that fires after `delay`.
    #[inline]
    #[must_use]
    pub fn after(delay: Time) -> Self {
        Self {
            schedule: Schedule::after(hw::millis(), to_millis(delay)),
        }
    }

    /// Returns `true` when the timer has expired.
    #[inline]
    pub fn ready(&mut self) -> bool {
        self.schedule.ready(hw::millis())
    }

    /// Restarts the timer from now.
    #[inline]
    pub fn reset(&mut self) {
        self.schedule.reset(hw::millis());
    }

    /// Stops the timer until reset or a period change.
    #[inline]
    pub const fn stop(&mut self) {
        self.schedule.stop();
    }

    /// Returns the configured period.
    #[inline]
    #[must_use]
    pub const fn get_period(&self) -> Time {
        Time::from_ms(self.schedule.period_ms())
    }

    /// Changes the period and restarts the timer.
    #[inline]
    pub fn set_period(&mut self, period: Time) {
        self.schedule.set_period(hw::millis(), to_millis(period));
    }
}

/// A 16-bit hardware timer built on Timer1.
#[derive(Debug)]
pub struct HwTimer {
    freq: Frequency,
    clock_select: u8,
}

impl HwTimer {
    /// Claims Timer1 and creates a stopped timer with its counter at zero.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Conflict`] when Timer1 is already owned by PWM, a servo
    /// bank, or another [`HwTimer`].
    #[inline]
    pub fn new() -> Result<Self> {
        if !timer_alloc::claim(1) {
            return Err(Error::Conflict);
        }

        hw::hw_new();

        Ok(Self {
            freq: Frequency::from_hz(CPU_HZ),
            clock_select: 1,
        })
    }

    /// Configures the tick frequency with the closest prescaler.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFrequency`] when the frequency cannot be
    /// reached.
    #[inline]
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let (clock_select, actual) =
            hw::hw_set_freq(freq.as_hz()).ok_or(Error::InvalidFrequency)?;

        self.clock_select = clock_select;
        self.freq = Frequency::from_hz(actual);

        Ok(())
    }

    /// Returns the actual tick frequency.
    #[inline]
    #[must_use]
    pub const fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Connects the clock.
    #[inline]
    pub fn start(&mut self) {
        hw::hw_start(self.clock_select);
    }

    /// Disconnects the clock.
    #[inline]
    pub fn stop(&mut self) {
        hw::hw_stop();
    }

    /// Resets the counter.
    #[inline]
    pub fn reset(&mut self) {
        hw::hw_reset();
    }

    /// Reads the 16-bit counter.
    #[inline]
    #[must_use]
    pub fn count(&self) -> u16 {
        hw::hw_count()
    }
}

impl Drop for HwTimer {
    fn drop(&mut self) {
        self.stop();
        timer_alloc::release(1);
    }
}
