//! Electrical and data quantities.

/// A voltage in whole microvolts.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Voltage(u32);

impl Voltage {
    /// Builds a voltage from microvolts.
    #[must_use]
    #[inline]
    pub const fn from_uv(uv: u32) -> Self {
        Self(uv)
    }

    /// Builds a voltage from millivolts, saturating.
    #[must_use]
    #[inline]
    pub const fn from_mv(mv: u32) -> Self {
        Self(mv.saturating_mul(1_000))
    }

    /// Builds a voltage from volts, saturating.
    #[must_use]
    #[inline]
    pub const fn from_v(v: u32) -> Self {
        Self(v.saturating_mul(1_000_000))
    }

    /// Returns the voltage in whole microvolts.
    #[must_use]
    #[inline]
    pub const fn as_uv(self) -> u32 {
        self.0
    }

    /// Returns the voltage in whole millivolts, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_mv(self) -> u32 {
        self.0 / 1_000
    }

    /// Returns the voltage in whole volts, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_v(self) -> u32 {
        self.0 / 1_000_000
    }
}

/// A current in whole microamperes.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Current(u32);

impl Current {
    /// Builds a current from microamperes.
    #[must_use]
    #[inline]
    pub const fn from_ua(ua: u32) -> Self {
        Self(ua)
    }

    /// Builds a current from milliamperes, saturating.
    #[must_use]
    #[inline]
    pub const fn from_ma(ma: u32) -> Self {
        Self(ma.saturating_mul(1_000))
    }

    /// Builds a current from amperes, saturating.
    #[must_use]
    #[inline]
    pub const fn from_a(a: u32) -> Self {
        Self(a.saturating_mul(1_000_000))
    }

    /// Returns the current in whole microamperes.
    #[must_use]
    #[inline]
    pub const fn as_ua(self) -> u32 {
        self.0
    }

    /// Returns the current in whole milliamperes, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_ma(self) -> u32 {
        self.0 / 1_000
    }

    /// Returns the current in whole amperes, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_a(self) -> u32 {
        self.0 / 1_000_000
    }
}

/// A power level in whole microwatts.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Power(u32);

impl Power {
    /// Builds a power level from microwatts.
    #[must_use]
    #[inline]
    pub const fn from_uw(uw: u32) -> Self {
        Self(uw)
    }

    /// Builds a power level from milliwatts, saturating.
    #[must_use]
    #[inline]
    pub const fn from_mw(mw: u32) -> Self {
        Self(mw.saturating_mul(1_000))
    }

    /// Builds a power level from watts, saturating.
    #[must_use]
    #[inline]
    pub const fn from_w(w: u32) -> Self {
        Self(w.saturating_mul(1_000_000))
    }

    /// Returns the power level in whole microwatts.
    #[must_use]
    #[inline]
    pub const fn as_uw(self) -> u32 {
        self.0
    }

    /// Returns the power level in whole milliwatts, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_mw(self) -> u32 {
        self.0 / 1_000
    }

    /// Returns the power level in whole watts, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_w(self) -> u32 {
        self.0 / 1_000_000
    }
}

/// A duty cycle percentage clamped to `0..=100`.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Percent(u8);

impl Percent {
    /// A zero percent duty cycle.
    pub const ZERO: Self = Self(0);

    /// A full duty cycle.
    pub const FULL: Self = Self(100);

    /// Builds a percentage, clamping values above 100.
    #[must_use]
    #[inline]
    pub const fn new(value: u32) -> Self {
        if value > 100 {
            Self::FULL
        } else {
            // `value` is at most 100, so it fits in the least significant byte.
            Self(value.to_le_bytes()[0])
        }
    }

    /// Returns the percentage as `0..=100`.
    #[must_use]
    #[inline]
    pub const fn as_percent(self) -> u8 {
        self.0
    }

    /// Returns the duty cycle in tenths of a percent.
    #[must_use]
    #[inline]
    pub const fn as_per_mille(self) -> u16 {
        self.0 as u16 * 10
    }
}

/// A byte count.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Bytes(u32);

impl Bytes {
    /// A zero byte count.
    pub const ZERO: Self = Self(0);

    /// Builds a byte count.
    #[must_use]
    #[inline]
    pub const fn from_bytes(bytes: u32) -> Self {
        Self(bytes)
    }

    /// Builds a byte count from kibibytes, saturating.
    #[must_use]
    #[inline]
    pub const fn from_kib(kib: u32) -> Self {
        Self(kib.saturating_mul(1_024))
    }

    /// Builds a byte count from mebibytes, saturating.
    #[must_use]
    #[inline]
    pub const fn from_mib(mib: u32) -> Self {
        Self(mib.saturating_mul(1_048_576))
    }

    /// Returns the number of bytes.
    #[must_use]
    #[inline]
    pub const fn as_bytes(self) -> u32 {
        self.0
    }

    /// Returns whole kibibytes, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_kib(self) -> u32 {
        self.0 / 1_024
    }

    /// Returns whole mebibytes, rounded down.
    #[must_use]
    #[inline]
    pub const fn as_mib(self) -> u32 {
        self.0 / 1_048_576
    }
}
