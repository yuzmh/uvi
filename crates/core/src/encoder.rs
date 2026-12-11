//! Quadrature encoders.
//!
//! [`Encoder`] decodes the two-channel quadrature signal of a rotary knob or a
//! motor shaft encoder with a lookup table, so a missed or repeated sample
//! cannot make the position drift. It is a pure state machine: pass the two pin
//! levels to [`Encoder::update`].
//!
//! Four quarter steps make one full quadrature cycle, which is one detent on a
//! standard mechanical knob and one count on most motor encoders.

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

    /// Feeds the two channel levels and returns the quarter-step delta.
    ///
    /// The result is `1`, `-1`, or `0` for an invalid or repeated sample. The
    /// reverse flag inverts the sign.
    #[inline]
    pub fn update(&mut self, channel_a: bool, channel_b: bool) -> i8 {
        let current = (u8::from(channel_a) << 1) | u8::from(channel_b);
        let index = usize::from((self.previous << 2) | current);

        self.previous = current;

        let delta = TRANSITIONS[index];

        if delta == 0 {
            return 0;
        }

        let signed = i32::from(delta);

        self.position = self.position.saturating_add(signed);

        if self.reverse { -delta } else { delta }
    }

    /// Returns the position in quarter steps.
    ///
    /// Divide by four to obtain the number of detents on a typical encoder.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> i32 {
        self.position
    }

    /// Returns the position in full quadrature cycles.
    ///
    /// This is one detent on a standard mechanical knob.
    #[inline]
    #[must_use]
    pub const fn detents(&self) -> i32 {
        self.position / 4
    }

    /// Resets the position to zero.
    #[inline]
    pub const fn reset(&mut self) {
        self.position = 0;
    }
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}
