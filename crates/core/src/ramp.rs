//! Slew-rate limiting for motors, servos, and smooth setpoints.
//!
//! [`Ramp`] limits the change per call. [`Slew`] limits the change per second
//! and is therefore independent of the call rate. Both work in integer units
//! and never allocate.

/// Saturates a 64-bit intermediate to the `i32` range.
#[inline]
fn saturate(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(if value > 0 { i32::MAX } else { i32::MIN })
}

/// A per-call slew-rate limiter.
///
/// Each call to [`Ramp::update`] moves the output toward the target by at most
/// `max_step` units.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    value: i32,
    step: i32,
}

impl Ramp {
    /// Creates a limiter that moves at most `max_step` units per call.
    #[inline]
    #[must_use]
    pub fn new(max_step: u32) -> Self {
        Self {
            value: 0,
            step: i32::try_from(max_step).unwrap_or(i32::MAX),
        }
    }

    /// Moves the output toward `target` and returns the new value.
    #[inline]
    pub const fn update(&mut self, target: i32) -> i32 {
        let delta = target.saturating_sub(self.value);

        self.value = if delta > self.step {
            self.value.saturating_add(self.step)
        } else if delta < -self.step {
            self.value.saturating_sub(self.step)
        } else {
            target
        };

        self.value
    }

    /// Returns the current value.
    #[inline]
    #[must_use]
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// Sets the current value without ramping.
    #[inline]
    pub const fn reset(&mut self, value: i32) {
        self.value = value;
    }

    /// Changes the maximum step per call.
    #[inline]
    pub fn set_max_step(&mut self, max_step: u32) {
        self.step = i32::try_from(max_step).unwrap_or(i32::MAX);
    }
}

/// A time-based slew-rate limiter.
///
/// The maximum change is expressed in units per second and the elapsed time is
/// given in milliseconds on every call, so the same limiter behaves identically
/// at any loop rate.
#[derive(Clone, Copy, Debug)]
pub struct Slew {
    value: i32,
    rate: i32,
}

impl Slew {
    /// Creates a limiter that moves at most `units_per_second` units per second.
    #[inline]
    #[must_use]
    pub fn new(units_per_second: u32) -> Self {
        Self {
            value: 0,
            rate: i32::try_from(units_per_second).unwrap_or(i32::MAX),
        }
    }

    /// Moves the output toward `target` over `dt_ms` milliseconds.
    #[inline]
    pub fn update(&mut self, target: i32, dt_ms: u32) -> i32 {
        let budget = i64::from(self.rate) * i64::from(dt_ms) / 1_000;
        let max_step = saturate(budget);
        let delta = target.saturating_sub(self.value);

        self.value = if delta > max_step {
            self.value.saturating_add(max_step)
        } else if delta < -max_step {
            self.value.saturating_sub(max_step)
        } else {
            target
        };

        self.value
    }

    /// Returns the current value.
    #[inline]
    #[must_use]
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// Sets the current value without ramping.
    #[inline]
    pub const fn reset(&mut self, value: i32) {
        self.value = value;
    }

    /// Changes the rate in units per second.
    #[inline]
    pub fn set_rate(&mut self, units_per_second: u32) {
        self.rate = i32::try_from(units_per_second).unwrap_or(i32::MAX);
    }
}
