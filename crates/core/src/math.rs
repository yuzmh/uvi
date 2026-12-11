//! Integer arithmetic helpers for embedded control code.
//!
//! Every function works on `i32` and uses 64-bit intermediates where an
//! intermediate product could overflow. No floating point is used, so the
//! module adds no `libm` dependency and no `f32`/`f64` runtime support.

use crate::arith::{div, mul_sat};

/// Clamps `value` into `min..=max`.
///
/// The bounds are swapped when they are given in the wrong order.
#[inline]
#[must_use]
pub const fn clamp(value: i32, min: i32, max: i32) -> i32 {
    let (low, high) = if min <= max { (min, max) } else { (max, min) };

    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

/// Maps a value from one range to another.
///
/// The input range is not clamped: values outside `in_min..=in_max` extrapolate
/// linearly. A degenerate input range returns `out_min`; a degenerate output
/// range returns the output bound.
#[inline]
#[must_use]
pub fn map(value: i32, in_min: i32, in_max: i32, out_min: i32, out_max: i32) -> i32 {
    let span = in_max.saturating_sub(in_min);

    if span == 0 {
        return out_min;
    }

    let numerator = mul_sat(
        value.saturating_sub(in_min),
        out_max.saturating_sub(out_min),
    );
    let scaled = div(numerator, span);

    out_min.saturating_add(scaled)
}

/// Maps a value from one range to another, clamped to the output range.
#[inline]
#[must_use]
pub fn map_clamped(value: i32, in_min: i32, in_max: i32, out_min: i32, out_max: i32) -> i32 {
    let mapped = map(value, in_min, in_max, out_min, out_max);

    clamp(mapped, out_min, out_max)
}

/// Returns the absolute value, saturating at [`i32::MAX`].
#[inline]
#[must_use]
pub const fn abs(value: i32) -> i32 {
    if value == i32::MIN {
        i32::MAX
    } else if value < 0 {
        -value
    } else {
        value
    }
}

/// Returns `-1`, `0`, or `1` for negative, zero, or positive values.
#[inline]
#[must_use]
pub const fn sign(value: i32) -> i32 {
    if value < 0 {
        -1
    } else if value > 0 {
        1
    } else {
        0
    }
}

/// Interpolates between `start` and `end`.
///
/// `numerator / denominator` is the position of the result between the two
/// bounds. A zero denominator returns `start`. The result is not clamped, so
/// fractions outside `0..=1` extrapolate.
#[inline]
#[must_use]
pub fn lerp(start: i32, end: i32, numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        return start;
    }

    let span = mul_sat(end.saturating_sub(start), numerator);
    let scaled = div(span, denominator);

    start.saturating_add(scaled)
}

/// Suppresses small values around zero.
///
/// Returns `0` for `-band..=band`, otherwise the value with `band` subtracted
/// from its magnitude. A negative band is treated as zero.
#[inline]
#[must_use]
pub const fn deadband(value: i32, band: i32) -> i32 {
    let width = abs(band);

    if value > width {
        value - width
    } else if value < -width {
        value + width
    } else {
        0
    }
}

/// Wraps `value` into `0..modulus`.
///
/// A non-positive modulus returns zero.
#[inline]
#[must_use]
pub fn wrap(value: i32, modulus: i32) -> i32 {
    if modulus <= 0 {
        return 0;
    }

    let quotient = div(value, modulus);
    let remainder = value.wrapping_sub(quotient.wrapping_mul(modulus));

    if remainder < 0 {
        remainder + modulus
    } else {
        remainder
    }
}
