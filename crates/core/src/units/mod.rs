//! Small, typed physical quantities.
//!
//! The representations are integer based so they compile to a handful of
//! instructions on AVR and never pull in floating point support. Conversions
//! saturate instead of overflowing.

mod electrical;
mod time;

pub use electrical::{Bytes, Current, Percent, Power, Voltage};
pub use time::{Baud, Frequency, Time};

/// Extension methods that attach units to integer literals.
///
/// ```
/// use una_core::{Time, Units};
///
/// assert_eq!(500.ms(), Time::from_ms(500));
/// assert_eq!(2.s(), Time::from_secs(2));
/// assert_eq!(16.mhz().as_hz(), 16_000_000);
/// ```
pub trait Units {
    /// Interprets the value as nanoseconds.
    fn ns(self) -> Time;

    /// Interprets the value as microseconds.
    fn us(self) -> Time;

    /// Interprets the value as milliseconds.
    fn ms(self) -> Time;

    /// Interprets the value as seconds.
    fn s(self) -> Time;

    /// Interprets the value as hertz.
    fn hz(self) -> Frequency;

    /// Interprets the value as kilohertz.
    fn khz(self) -> Frequency;

    /// Interprets the value as megahertz.
    fn mhz(self) -> Frequency;

    /// Interprets the value as a baud rate.
    fn baud(self) -> Baud;

    /// Interprets the value as microvolts.
    fn uv(self) -> Voltage;

    /// Interprets the value as millivolts.
    fn mv(self) -> Voltage;

    /// Interprets the value as volts.
    fn v(self) -> Voltage;

    /// Interprets the value as microamperes.
    fn ua(self) -> Current;

    /// Interprets the value as milliamperes.
    fn ma(self) -> Current;

    /// Interprets the value as amperes.
    fn a(self) -> Current;

    /// Interprets the value as microwatts.
    fn uw(self) -> Power;

    /// Interprets the value as milliwatts.
    fn mw(self) -> Power;

    /// Interprets the value as watts.
    fn w(self) -> Power;

    /// Interprets the value as a percentage, clamping at 100.
    fn percent(self) -> Percent;

    /// Interprets the value as bytes.
    fn bytes(self) -> Bytes;

    /// Interprets the value as kibibytes.
    fn kib(self) -> Bytes;

    /// Interprets the value as mebibytes.
    fn mib(self) -> Bytes;
}

impl Units for u32 {
    #[inline(always)]
    fn ns(self) -> Time {
        Time::from_ns(self)
    }

    #[inline(always)]
    fn us(self) -> Time {
        Time::from_us(self)
    }

    #[inline(always)]
    fn ms(self) -> Time {
        Time::from_ms(self)
    }

    #[inline(always)]
    fn s(self) -> Time {
        Time::from_secs(self)
    }

    #[inline(always)]
    fn hz(self) -> Frequency {
        Frequency::from_hz(self)
    }

    #[inline(always)]
    fn khz(self) -> Frequency {
        Frequency::from_khz(self)
    }

    #[inline(always)]
    fn mhz(self) -> Frequency {
        Frequency::from_mhz(self)
    }

    #[inline(always)]
    fn baud(self) -> Baud {
        Baud::from_baud(self)
    }

    #[inline(always)]
    fn uv(self) -> Voltage {
        Voltage::from_uv(self)
    }

    #[inline(always)]
    fn mv(self) -> Voltage {
        Voltage::from_mv(self)
    }

    #[inline(always)]
    fn v(self) -> Voltage {
        Voltage::from_v(self)
    }

    #[inline(always)]
    fn ua(self) -> Current {
        Current::from_ua(self)
    }

    #[inline(always)]
    fn ma(self) -> Current {
        Current::from_ma(self)
    }

    #[inline(always)]
    fn a(self) -> Current {
        Current::from_a(self)
    }

    #[inline(always)]
    fn uw(self) -> Power {
        Power::from_uw(self)
    }

    #[inline(always)]
    fn mw(self) -> Power {
        Power::from_mw(self)
    }

    #[inline(always)]
    fn w(self) -> Power {
        Power::from_w(self)
    }

    #[inline(always)]
    fn percent(self) -> Percent {
        Percent::new(self)
    }

    #[inline(always)]
    fn bytes(self) -> Bytes {
        Bytes::from_bytes(self)
    }

    #[inline(always)]
    fn kib(self) -> Bytes {
        Bytes::from_kib(self)
    }

    #[inline(always)]
    fn mib(self) -> Bytes {
        Bytes::from_mib(self)
    }
}
