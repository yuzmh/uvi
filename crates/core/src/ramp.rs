//! Per-call slew-rate limiting.
//!
//! [`Ramp`] moves a command toward its target by at most a fixed number of
//! units per call. Call it at a fixed rate to obtain a fixed slope. It is the
//! lightest way to soften a setpoint step without a timer or floating point.

/// Converts a step count to `i32`, saturating at [`i32::MAX`].
#[inline]
const fn to_i32_sat(value: u32) -> i32 {
    if value > i32::MAX as u32 {
        i32::MAX
    } else {
        let bytes = value.to_le_bytes();
        i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    }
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
    pub const fn new(max_step: u32) -> Self {
        Self {
            value: 0,
            step: to_i32_sat(max_step),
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
    pub const fn set_max_step(&mut self, max_step: u32) {
        self.step = to_i32_sat(max_step);
    }
}
