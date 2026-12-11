//! Compact integer arithmetic shared by the control modules.
//!
//! The generic 32-bit division routine of `compiler_builtins` is larger than a
//! kilobyte on AVR, and 64-bit division is close to three kilobytes. The
//! helpers below implement the few operations the framework needs with small
//! shift-and-subtract loops.

/// Divides two signed 32-bit integers.
///
/// A zero divisor returns zero. The quotient saturates at [`i32::MAX`] when the
/// true result does not fit.
#[cfg(any(feature = "pid", feature = "filter"))]
#[inline]
pub fn div(numerator: i32, denominator: i32) -> i32 {
    if denominator == 0 {
        return 0;
    }

    let negative = (numerator < 0) != (denominator < 0);
    let numerator = numerator.unsigned_abs();
    let denominator = denominator.unsigned_abs();
    let mut quotient = 0_u32;
    let mut remainder = 0_u32;
    let mut mask = 1_u32 << 31;

    while mask != 0 {
        remainder = (remainder << 1) | u32::from(numerator & mask != 0);

        if remainder >= denominator {
            remainder -= denominator;
            quotient |= mask;
        }

        mask >>= 1;
    }

    let value = i32::try_from(quotient).unwrap_or(i32::MAX);

    if negative {
        value.saturating_neg()
    } else {
        value
    }
}

/// Divides two unsigned 32-bit integers and returns the quotient and remainder.
///
/// A zero divisor returns `(0, numerator)`.
#[cfg(all(
    target_arch = "avr",
    any(
        feature = "tone",
        feature = "pwm",
        feature = "uart",
        feature = "spi",
        feature = "i2c"
    )
))]
#[inline]
pub fn divmod_u32(numerator: u32, denominator: u32) -> (u32, u32) {
    if denominator == 0 {
        return (0, numerator);
    }

    let mut quotient = 0_u32;
    let mut remainder = 0_u32;
    let mut mask = 1_u32 << 31;

    while mask != 0 {
        remainder = (remainder << 1) | u32::from(numerator & mask != 0);

        if remainder >= denominator {
            remainder -= denominator;
            quotient |= mask;
        }

        mask >>= 1;
    }

    (quotient, remainder)
}

/// Multiplies two signed 32-bit integers, saturating on overflow.
#[cfg(feature = "pid")]
#[inline]
pub fn mul_sat(left: i32, right: i32) -> i32 {
    let product = i64::from(left) * i64::from(right);

    i32::try_from(product).unwrap_or(if product > 0 { i32::MAX } else { i32::MIN })
}
