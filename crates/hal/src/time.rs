//! Monotonic time, software timers, and hardware timers.

/// A point in monotonic time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instant;

/// A non-blocking software timer.
#[derive(Debug)]
pub struct Timer;

/// A hardware timer peripheral.
#[derive(Debug)]
pub struct HwTimer;
