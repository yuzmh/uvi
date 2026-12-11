//! A duration represented as whole microseconds.
//!
//! Microseconds keep the type useful for delays from nanoseconds to roughly
//! 71 minutes while remaining a single 32-bit word. Sub-microsecond input is
//! rounded up so a delay is never shorter than requested.

/// A duration represented as whole microseconds.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Time(u32);

impl Time {
    /// A zero duration.
    pub const ZERO: Self = Self(0);

    /// The longest representable duration.
    pub const MAX: Self = Self(u32::MAX);

    /// Builds a duration from whole microseconds.
    #[must_use]
    #[inline]
    pub const fn from_us(us: u32) -> Self {
        Self(us)
    }

    /// Builds a duration from whole milliseconds, saturating.
    #[must_use]
    #[inline]
    pub const fn from_ms(ms: u32) -> Self {
        Self(ms.saturating_mul(1_000))
    }

    /// Builds a duration from whole seconds, saturating.
    #[must_use]
    #[inline]
    pub const fn from_secs(secs: u32) -> Self {
        Self(secs.saturating_mul(1_000_000))
    }

    /// Builds a duration from nanoseconds, rounding up, saturating.
    #[must_use]
    #[inline]
    pub const fn from_ns(ns: u32) -> Self {
        Self(ns / 1_000 + ((ns % 1_000) != 0) as u32)
    }

    /// Returns the duration in whole microseconds.
    #[must_use]
    #[inline]
    pub const fn as_us(self) -> u32 {
        self.0
    }

    /// Returns the duration in whole milliseconds, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_ms(self) -> u32 {
        self.0 / 1_000
    }

    /// Returns the duration in whole seconds, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_secs(self) -> u32 {
        self.0 / 1_000_000
    }

    /// Returns the duration in nanoseconds, saturating.
    #[must_use]
    #[inline]
    pub const fn as_ns(self) -> u32 {
        self.0.saturating_mul(1_000)
    }

    /// Returns `true` when the duration is zero.
    #[must_use]
    #[inline]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Adds two durations, saturating at [`Time::MAX`].
    #[must_use]
    #[inline]
    pub const fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    /// Subtracts two durations, saturating at [`Time::ZERO`].
    #[must_use]
    #[inline]
    pub const fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    /// Returns the smaller of two durations.
    #[must_use]
    #[inline]
    pub const fn min(self, other: Self) -> Self {
        if self.0 < other.0 { self } else { other }
    }

    /// Returns the larger of two durations.
    #[must_use]
    #[inline]
    pub const fn max(self, other: Self) -> Self {
        if self.0 > other.0 { self } else { other }
    }
}

/// A frequency in whole hertz.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Frequency(u32);

impl Frequency {
    /// A zero frequency.
    pub const ZERO: Self = Self(0);

    /// Builds a frequency from hertz.
    #[must_use]
    #[inline]
    pub const fn from_hz(hz: u32) -> Self {
        Self(hz)
    }

    /// Builds a frequency from kilohertz, saturating.
    #[must_use]
    #[inline]
    pub const fn from_khz(khz: u32) -> Self {
        Self(khz.saturating_mul(1_000))
    }

    /// Builds a frequency from megahertz, saturating.
    #[must_use]
    #[inline]
    pub const fn from_mhz(mhz: u32) -> Self {
        Self(mhz.saturating_mul(1_000_000))
    }

    /// Returns the frequency in whole hertz.
    #[must_use]
    #[inline]
    pub const fn as_hz(self) -> u32 {
        self.0
    }

    /// Returns the frequency in whole kilohertz, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_khz(self) -> u32 {
        self.0 / 1_000
    }

    /// Returns the period in whole microseconds, rounded down.
    #[must_use]
    #[inline]
    pub const fn period(self) -> Time {
        match 1_000_000_u32.checked_div(self.0) {
            Some(us) => Time::from_us(us),
            None => Time::ZERO,
        }
    }
}

/// A UART baud rate.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Baud(u32);

impl Baud {
    /// Builds a baud rate from its numeric value.
    #[must_use]
    #[inline]
    pub const fn from_baud(baud: u32) -> Self {
        Self(baud)
    }

    /// Returns the numeric baud rate.
    #[must_use]
    #[inline]
    pub const fn as_baud(self) -> u32 {
        self.0
    }
}
