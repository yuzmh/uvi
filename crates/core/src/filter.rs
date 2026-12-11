//! Fixed-point filters for noisy sensor readings.
//!
//! All filters operate on `i32` samples and never allocate. The moving-average
//! and median filters take the window length as a const generic, so the buffer
//! lives inline in the value.

use crate::arith::div;

/// An exponential moving average.
///
/// The smoothing factor is a power of two: a `shift` of `n` gives a new weight
/// of `1 / 2^n` to each sample, which compiles to an arithmetic shift.
#[derive(Clone, Copy, Debug)]
pub struct Ema {
    value: i32,
    shift: u8,
}

impl Ema {
    /// Creates a filter with a `shift` in `1..=8`.
    ///
    /// Values outside the range are clamped. Larger shifts smooth more.
    #[inline]
    #[must_use]
    pub const fn new(shift: u8) -> Self {
        let shift = if shift < 1 {
            1
        } else if shift > 8 {
            8
        } else {
            shift
        };

        Self { value: 0, shift }
    }

    /// Feeds a sample and returns the new average.
    #[inline]
    pub fn update(&mut self, sample: i32) -> i32 {
        let divisor = 1_i64 << self.shift;
        let delta = (i64::from(sample) - i64::from(self.value)) / divisor;
        let next = i64::from(self.value) + delta;

        self.value = i32::try_from(next).unwrap_or(if next > 0 { i32::MAX } else { i32::MIN });

        self.value
    }

    /// Returns the current average.
    #[inline]
    #[must_use]
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// Replaces the current average without smoothing.
    #[inline]
    pub const fn reset(&mut self, value: i32) {
        self.value = value;
    }
}

impl Default for Ema {
    fn default() -> Self {
        Self::new(3)
    }
}

/// A moving average over the last `N` samples.
///
/// The sum saturates instead of wrapping. Keep the window short enough that a
/// full window of samples fits in `i32`, which is the normal case for sensor
/// readings.
#[derive(Clone, Copy, Debug)]
pub struct MovingAverage<const N: usize> {
    buffer: [i32; N],
    index: usize,
    count: usize,
    sum: i32,
}

impl<const N: usize> MovingAverage<N> {
    /// Creates an empty filter.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buffer: [0; N],
            index: 0,
            count: 0,
            sum: 0,
        }
    }

    /// Feeds a sample and returns the average of the window.
    ///
    /// A zero-length window always returns zero.
    #[inline]
    pub fn update(&mut self, sample: i32) -> i32 {
        if N == 0 {
            return 0;
        }

        self.sum = self
            .sum
            .saturating_sub(self.buffer[self.index])
            .saturating_add(sample);
        self.buffer[self.index] = sample;
        self.index += 1;

        if self.index == N {
            self.index = 0;
        }

        if self.count < N {
            self.count += 1;
        }

        let divisor = i32::try_from(self.count).unwrap_or(1);

        div(self.sum, divisor)
    }

    /// Returns the average of the samples seen so far.
    #[inline]
    #[must_use]
    pub fn value(&self) -> i32 {
        if self.count == 0 {
            return 0;
        }

        let divisor = i32::try_from(self.count).unwrap_or(1);

        div(self.sum, divisor)
    }

    /// Returns the number of samples in the window.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Returns `true` when no sample has been recorded.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Clears the window.
    #[inline]
    pub const fn reset(&mut self) {
        self.buffer = [0; N];
        self.index = 0;
        self.count = 0;
        self.sum = 0;
    }
}

impl<const N: usize> Default for MovingAverage<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// A median filter over the last `N` samples.
///
/// The window is sorted on every update. Keep `N` small: the cost is
/// `O(N^2)` in the worst case and no allocation is performed.
#[derive(Clone, Copy, Debug)]
pub struct Median<const N: usize> {
    buffer: [i32; N],
    index: usize,
    count: usize,
}

impl<const N: usize> Median<N> {
    /// Creates an empty filter.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buffer: [0; N],
            index: 0,
            count: 0,
        }
    }

    /// Feeds a sample and returns the middle value of the window.
    #[inline]
    pub fn update(&mut self, sample: i32) -> i32 {
        if N == 0 {
            return 0;
        }

        self.buffer[self.index] = sample;
        self.index += 1;

        if self.index == N {
            self.index = 0;
        }

        if self.count < N {
            self.count += 1;
        }

        let mut sorted = self.buffer;
        let len = self.count;

        for position in 1..len {
            let value = sorted[position];
            let mut scan = position;

            while scan > 0 && sorted[scan - 1] > value {
                sorted[scan] = sorted[scan - 1];
                scan -= 1;
            }

            sorted[scan] = value;
        }

        sorted[len / 2]
    }

    /// Returns the number of samples in the window.
    #[inline]
    #[must_use]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Returns `true` when no sample has been recorded.
    #[inline]
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Clears the window.
    #[inline]
    pub const fn reset(&mut self) {
        self.buffer = [0; N];
        self.index = 0;
        self.count = 0;
    }
}

impl<const N: usize> Default for Median<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// A two-level switch with hysteresis.
///
/// The output turns on above `high` and off below `low`, so noise around a
/// single threshold does not toggle the output.
#[derive(Clone, Copy, Debug)]
pub struct Hysteresis {
    low: i32,
    high: i32,
    state: bool,
}

impl Hysteresis {
    /// Creates an off switch with the given thresholds.
    ///
    /// The bounds are swapped when they are given in the wrong order.
    #[inline]
    #[must_use]
    pub const fn new(low: i32, high: i32) -> Self {
        let (low, high) = if low <= high {
            (low, high)
        } else {
            (high, low)
        };

        Self {
            low,
            high,
            state: false,
        }
    }

    /// Feeds a value and returns the new state.
    #[inline]
    pub const fn update(&mut self, value: i32) -> bool {
        if self.state {
            if value < self.low {
                self.state = false;
            }
        } else if value > self.high {
            self.state = true;
        }

        self.state
    }

    /// Returns the current state.
    #[inline]
    #[must_use]
    pub const fn state(&self) -> bool {
        self.state
    }

    /// Forces the state.
    #[inline]
    pub const fn reset(&mut self, state: bool) {
        self.state = state;
    }
}

impl Default for Hysteresis {
    fn default() -> Self {
        Self::new(-1, 1)
    }
}
