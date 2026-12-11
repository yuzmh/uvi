//! A hardware-independent deadline scheduler.
//!
//! [`Schedule`] stores only a deadline and a packed period, making it eight
//! bytes on AVR. All arithmetic is wrapping, so a 32-bit millisecond clock can
//! run for weeks without special handling at the wrap point.

/// An active bit in the packed period word.
const ACTIVE: u32 = 1 << 31;

/// A periodic bit in the packed period word.
const PERIODIC: u32 = 1 << 30;

/// The period bits, excluding the two flag bits.
const PERIOD_MASK: u32 = !(ACTIVE | PERIODIC);

/// A one-shot or periodic deadline based on a wrapping millisecond clock.
///
/// ```
/// use una_core::Schedule;
///
/// let mut schedule = Schedule::every(1_000, 500);
///
/// assert!(!schedule.ready(1_499));
/// assert!(schedule.ready(1_500));
/// assert!(schedule.ready(2_000));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Schedule {
    next: u32,
    period: u32,
}

impl Schedule {
    /// Starts a periodic schedule that first expires after `period_ms`.
    ///
    /// A zero period is treated as one millisecond so the schedule cannot
    /// become a busy loop.
    #[must_use]
    #[inline]
    pub const fn every(now: u32, period_ms: u32) -> Self {
        let period = if period_ms > PERIOD_MASK {
            PERIOD_MASK
        } else if period_ms == 0 {
            1
        } else {
            period_ms
        };

        Self {
            next: now.wrapping_add(period),
            period: ACTIVE | PERIODIC | period,
        }
    }

    /// Starts a one-shot schedule that expires after `delay_ms`.
    #[must_use]
    #[inline]
    pub const fn after(now: u32, delay_ms: u32) -> Self {
        let delay = if delay_ms > PERIOD_MASK {
            PERIOD_MASK
        } else {
            delay_ms
        };

        Self {
            next: now.wrapping_add(delay),
            period: ACTIVE | delay,
        }
    }

    /// Returns `true` if the schedule is active.
    #[must_use]
    #[inline]
    pub const fn is_active(self) -> bool {
        self.period & ACTIVE != 0
    }

    /// Returns `true` if the schedule repeats.
    #[must_use]
    #[inline]
    pub const fn is_periodic(self) -> bool {
        self.period & PERIODIC != 0
    }

    /// Returns the configured period or one-shot delay in milliseconds.
    #[must_use]
    #[inline]
    pub const fn period_ms(self) -> u32 {
        self.period & PERIOD_MASK
    }

    /// Returns the absolute deadline in the wrapping clock's ticks.
    #[must_use]
    #[inline]
    pub const fn deadline(self) -> u32 {
        self.next
    }

    /// Checks whether the deadline has been reached.
    ///
    /// For a periodic schedule, the next deadline advances by exactly one
    /// period. If the consumer fell more than one period behind, the schedule
    /// is resynchronized to `now + period` instead of firing repeatedly in a
    /// tight loop. A one-shot schedule becomes inactive after firing.
    #[inline]
    pub const fn ready(&mut self, now: u32) -> bool {
        if !self.is_active() {
            return false;
        }

        if now.wrapping_sub(self.next) >= (1 << 31) {
            return false;
        }

        if self.is_periodic() {
            let period = self.period_ms();

            self.next = self.next.wrapping_add(period);

            if now.wrapping_sub(self.next) < (1 << 31) {
                self.next = now.wrapping_add(period);
            }
        } else {
            self.period &= !ACTIVE;
        }

        true
    }

    /// Restarts the schedule from `now`, preserving its period and kind.
    #[inline]
    pub const fn reset(&mut self, now: u32) {
        let period = self.period_ms();

        self.next = now.wrapping_add(period);
        self.period |= ACTIVE;
    }

    /// Stops the schedule until [`Schedule::reset`] or [`Schedule::set_period`].
    #[inline]
    pub const fn stop(&mut self) {
        self.period &= !ACTIVE;
    }

    /// Changes the period and restarts the schedule from `now`.
    ///
    /// A zero period is treated as one millisecond for periodic schedules.
    #[inline]
    pub const fn set_period(&mut self, now: u32, period_ms: u32) {
        let periodic = self.is_periodic();
        let mut period = if period_ms > PERIOD_MASK {
            PERIOD_MASK
        } else {
            period_ms
        };

        if periodic && period == 0 {
            period = 1;
        }

        self.period = ACTIVE | period;

        if periodic {
            self.period |= PERIODIC;
        }

        self.next = now.wrapping_add(period);
    }
}
