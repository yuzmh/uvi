//! A fixed-point PID controller.
//!
//! The controller works entirely in integers: no floating point support and no
//! 64-bit arithmetic are pulled in. Gains are expressed in Q8 format, so a gain
//! of `256` means `1.0`, `128` means `0.5`, and `384` means `1.5`.
//!
//! The derivative term is calculated on the measurement rather than on the
//! error, which avoids the derivative kick when the setpoint changes. The
//! integral term is clamped, and the output is clamped to the configured
//! limits. Intermediate products saturate instead of wrapping.

use crate::arith::{div, mul_sat};

/// A PID controller with Q8 gains.
///
/// ```ignore
/// let mut pid = Pid::new(256, 64, 32);
/// pid.set_output_limits(-255, 255);
/// let command = pid.update(1_000, measured, 10);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Pid {
    kp: i32,
    ki: i32,
    kd: i32,
    integral: i32,
    previous: i32,
    output_min: i32,
    output_max: i32,
    integral_min: i32,
    integral_max: i32,
}

impl Pid {
    /// Creates a controller with the given Q8 gains.
    ///
    /// The output limits default to the full `i32` range and the integral term
    /// is limited to `-32_768..=32_767` output units.
    #[inline]
    #[must_use]
    pub const fn new(kp: i32, ki: i32, kd: i32) -> Self {
        Self {
            kp,
            ki,
            kd,
            integral: 0,
            previous: 0,
            output_min: i32::MIN,
            output_max: i32::MAX,
            integral_min: -32_768,
            integral_max: 32_767,
        }
    }

    /// Replaces the Q8 gains.
    #[inline]
    pub const fn set_gains(&mut self, kp: i32, ki: i32, kd: i32) {
        self.kp = kp;
        self.ki = ki;
        self.kd = kd;
    }

    /// Returns the Q8 gains as `(kp, ki, kd)`.
    #[inline]
    #[must_use]
    pub const fn gains(&self) -> (i32, i32, i32) {
        (self.kp, self.ki, self.kd)
    }

    /// Sets the output limits.
    ///
    /// The bounds are swapped when they are given in the wrong order.
    #[inline]
    pub const fn set_output_limits(&mut self, min: i32, max: i32) {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };

        self.output_min = min;
        self.output_max = max;
    }

    /// Sets the integral limits in output units.
    ///
    /// The bounds are swapped when they are given in the wrong order. Setting
    /// both to zero disables the integral term.
    #[inline]
    pub fn set_integral_limits(&mut self, min: i32, max: i32) {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };

        self.integral_min = min;
        self.integral_max = max;
        self.integral = self
            .integral
            .clamp(min.saturating_mul(256), max.saturating_mul(256));
    }

    /// Clears the integral and derivative history.
    #[inline]
    pub const fn reset(&mut self) {
        self.integral = 0;
        self.previous = 0;
    }

    /// Returns the integral term in output units.
    #[inline]
    #[must_use]
    pub const fn integral(&self) -> i32 {
        self.integral / 256
    }

    /// Computes one control step.
    ///
    /// `dt_ms` is the elapsed time since the previous call. A zero interval
    /// keeps the integral term unchanged and disables the derivative term,
    /// which is useful when the controller is called more than once in the same
    /// millisecond.
    #[inline]
    pub fn update(&mut self, setpoint: i32, measured: i32, dt_ms: u32) -> i32 {
        let error = setpoint.saturating_sub(measured);
        let proportional = mul_sat(self.kp, error) / 256;
        let mut derivative = 0_i32;

        if dt_ms > 0 {
            let dt = i32::try_from(dt_ms).unwrap_or(i32::MAX);
            let delta = measured.saturating_sub(self.previous);
            let numerator = mul_sat(mul_sat(self.kd, delta), 1_000);
            let denominator = mul_sat(256, dt);

            derivative = div(numerator, denominator).saturating_neg();

            let increment = div(mul_sat(mul_sat(self.ki, error), dt), 1_000);
            self.integral = self.integral.saturating_add(increment);
        }

        self.previous = measured;
        self.integral = self.integral.clamp(
            mul_sat(self.integral_min, 256),
            mul_sat(self.integral_max, 256),
        );

        let output = proportional
            .saturating_add(self.integral / 256)
            .saturating_add(derivative);

        output.clamp(self.output_min, self.output_max)
    }
}
