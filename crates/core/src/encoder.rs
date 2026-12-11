//! Quadrature encoders.
//!
//! [`Encoder`] decodes the two-channel quadrature signal with a lookup table,
//! so a missed or repeated sample cannot make the position drift. It is a pure
//! state machine; [`EncoderPins`] reads a pair of pulled-up pins for you.

/// The direction of one encoder transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// The encoder moved toward increasing positions.
    Forward,
    /// The encoder moved toward decreasing positions.
    Backward,
}

/// Number of quarter steps accumulated per full quadrature cycle.
const QUARTER_STEPS: i32 = 4;

/// Transition table indexed by `(previous << 2) | current`.
///
/// Each valid one-bit transition contributes `+1` or `-1`; a two-bit jump is
/// ignored because it means a sample was lost.
const TRANSITIONS: [i8; 16] = [0, 1, -1, 0, -1, 0, 0, 1, 1, 0, 0, -1, 0, -1, 1, 0];

/// A quadrature decoder.
#[derive(Clone, Copy, Debug)]
pub struct Encoder {
    previous: u8,
    position: i32,
    reverse: bool,
}

impl Encoder {
    /// Creates a decoder at position zero.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            previous: 0,
            position: 0,
            reverse: false,
        }
    }

    /// Inverts the reported direction.
    #[inline]
    pub const fn set_reverse(&mut self, reverse: bool) {
        self.reverse = reverse;
    }

    /// Feeds the two channel levels.
    ///
    /// Returns the direction when a valid transition was decoded, or `None`
    /// for an invalid or repeated sample.
    #[inline]
    pub fn update(&mut self, channel_a: bool, channel_b: bool) -> Option<Direction> {
        let current = (u8::from(channel_a) << 1) | u8::from(channel_b);
        let index = usize::from((self.previous << 2) | current);

        self.previous = current;

        let delta = i32::from(TRANSITIONS[index]);

        if delta == 0 {
            return None;
        }

        self.position = self.position.saturating_add(delta);
        let forward = delta > 0;

        Some(if forward == self.reverse {
            Direction::Backward
        } else {
            Direction::Forward
        })
    }

    /// Returns the position in quarter steps.
    ///
    /// Divide by four to obtain the number of detents on a typical encoder.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> i32 {
        self.position
    }

    /// Resets the position to zero.
    #[inline]
    pub const fn reset(&mut self) {
        self.position = 0;
    }

    /// Returns the number of quarter steps in one full cycle.
    #[inline]
    #[must_use]
    pub const fn quarter_steps() -> i32 {
        QUARTER_STEPS
    }
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(feature = "gpio", target_arch = "avr"))]
mod pins {
    use super::{Direction, Encoder};
    use crate::Result;
    use crate::gpio::{Mode, Pin};

    /// A quadrature encoder bound to two pulled-up pins.
    #[derive(Debug)]
    pub struct EncoderPins {
        channel_a: Pin,
        channel_b: Pin,
        encoder: Encoder,
    }

    impl EncoderPins {
        /// Claims both pins and enables their pull-ups.
        ///
        /// # Errors
        ///
        /// Returns the errors of [`Pin::mode`], such as [`crate::Error::PinInUse`].
        pub fn new(mut channel_a: Pin, mut channel_b: Pin) -> Result<Self> {
            channel_a.mode(Mode::InputPullup)?;
            channel_b.mode(Mode::InputPullup)?;

            Ok(Self {
                channel_a,
                channel_b,
                encoder: Encoder::new(),
            })
        }

        /// Samples both channels and returns the decoded direction.
        #[inline]
        pub fn update(&mut self) -> Option<Direction> {
            self.encoder
                .update(self.channel_a.read(), self.channel_b.read())
        }

        /// Returns the position in quarter steps.
        #[inline]
        #[must_use]
        pub const fn position(&self) -> i32 {
            self.encoder.position()
        }

        /// Resets the position to zero.
        #[inline]
        pub const fn reset(&mut self) {
            self.encoder.reset();
        }

        /// Inverts the reported direction.
        #[inline]
        pub const fn set_reverse(&mut self, reverse: bool) {
            self.encoder.set_reverse(reverse);
        }

        /// Returns the raw decoder.
        #[inline]
        #[must_use]
        pub const fn state(&self) -> &Encoder {
            &self.encoder
        }
    }
}

#[cfg(all(feature = "gpio", target_arch = "avr"))]
pub use pins::EncoderPins;
