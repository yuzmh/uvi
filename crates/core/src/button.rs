//! Debounced buttons with press, release, and hold events.
//!
//! [`Button`] is a pure state machine: feed it the raw level and a millisecond
//! timestamp. It removes contact bounce, reports edges once, and detects a
//! long press. [`ButtonPin`] wraps a pulled-up [`Pin`] and reads the clock
//! automatically when the `timer` feature is enabled.

/// Bit set when a press was detected.
const LATCH_PRESSED: u8 = 1 << 0;

/// Bit set when a release was detected.
const LATCH_RELEASED: u8 = 1 << 1;

/// Bit set when a long press was detected.
const LATCH_HOLD: u8 = 1 << 2;

/// Takes one latch bit.
#[inline]
const fn take(latches: &mut u8, bit: u8) -> bool {
    let set = *latches & bit != 0;
    *latches &= !bit;
    set
}

/// A debounced button state machine.
///
/// The timestamp is supplied by the caller so the type stays testable on the
/// host and works with any time source.
#[derive(Clone, Copy, Debug)]
pub struct Button {
    debounce_ms: u32,
    hold_ms: u32,
    stable: bool,
    candidate: bool,
    changed_at: u32,
    latches: u8,
    pressed_at: u32,
    hold_fired: bool,
}

impl Button {
    /// Creates a button with a 20 ms debounce time and a 1 s hold time.
    #[inline]
    #[must_use]
    pub const fn new() -> Self {
        Self::with_debounce(20)
    }

    /// Creates a button with a custom debounce time.
    #[inline]
    #[must_use]
    pub const fn with_debounce(debounce_ms: u32) -> Self {
        Self {
            debounce_ms,
            hold_ms: 1_000,
            stable: false,
            candidate: false,
            changed_at: 0,
            latches: 0,
            pressed_at: 0,
            hold_fired: false,
        }
    }

    /// Changes the minimum duration of a long press.
    #[inline]
    pub const fn set_hold_time(&mut self, hold_ms: u32) {
        self.hold_ms = hold_ms;
    }

    /// Feeds the raw level and the current millisecond timestamp.
    ///
    /// A `true` level means the button is pressed. The wrap of the 32-bit
    /// millisecond counter is handled, so the button keeps working after
    /// 49.7 days.
    #[inline]
    pub const fn update(&mut self, pressed: bool, now_ms: u32) {
        if pressed != self.candidate {
            self.candidate = pressed;
            self.changed_at = now_ms;
        }

        if self.candidate != self.stable && now_ms.wrapping_sub(self.changed_at) >= self.debounce_ms
        {
            self.stable = self.candidate;

            if self.stable {
                self.latches |= LATCH_PRESSED;
                self.pressed_at = now_ms;
            } else {
                self.latches |= LATCH_RELEASED;
            }

            self.hold_fired = false;
        }

        if self.stable && !self.hold_fired && now_ms.wrapping_sub(self.pressed_at) >= self.hold_ms {
            self.hold_fired = true;
            self.latches |= LATCH_HOLD;
        }
    }

    /// Returns the debounced level.
    #[inline]
    #[must_use]
    pub const fn is_pressed(&self) -> bool {
        self.stable
    }

    /// Returns how long the button has been held, or zero when released.
    #[inline]
    #[must_use]
    pub const fn held_ms(&self, now_ms: u32) -> u32 {
        if self.stable {
            now_ms.wrapping_sub(self.pressed_at)
        } else {
            0
        }
    }

    /// Returns `true` once per press and clears the event.
    #[inline]
    pub const fn took_press(&mut self) -> bool {
        take(&mut self.latches, LATCH_PRESSED)
    }

    /// Returns `true` once per release and clears the event.
    #[inline]
    pub const fn took_release(&mut self) -> bool {
        take(&mut self.latches, LATCH_RELEASED)
    }

    /// Returns `true` once per long press and clears the event.
    #[inline]
    pub const fn took_hold(&mut self) -> bool {
        take(&mut self.latches, LATCH_HOLD)
    }

    /// Clears every pending event and the debounced state.
    #[inline]
    pub const fn reset(&mut self) {
        self.stable = false;
        self.candidate = false;
        self.changed_at = 0;
        self.latches = 0;
        self.pressed_at = 0;
        self.hold_fired = false;
    }
}

impl Default for Button {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(feature = "gpio", feature = "timer", target_arch = "avr"))]
mod pin {
    use super::Button;
    use crate::Result;
    use crate::gpio::{Mode, Pin};
    use crate::timer::Instant;

    /// A button bound to a pulled-up pin and the millisecond clock.
    ///
    /// The constructor enables the internal pull-up, so the pin must be wired
    /// to ground when the button is pressed.
    #[derive(Debug)]
    pub struct ButtonPin {
        pin: Pin,
        button: Button,
    }

    impl ButtonPin {
        /// Claims `pin`, enables its pull-up, and creates the debouncer.
        ///
        /// # Errors
        ///
        /// Returns the errors of [`Pin::mode`], such as [`crate::Error::PinInUse`].
        pub fn new(mut pin: Pin) -> Result<Self> {
            pin.mode(Mode::InputPullup)?;

            Ok(Self {
                pin,
                button: Button::new(),
            })
        }

        /// Samples the pin and advances the debouncer.
        #[inline]
        pub fn update(&mut self) {
            let pressed = !self.pin.read();
            self.button.update(pressed, Instant::now().as_millis());
        }

        /// Returns the debounced level.
        #[inline]
        #[must_use]
        pub const fn is_pressed(&self) -> bool {
            self.button.is_pressed()
        }

        /// Returns `true` once per press and clears the event.
        #[inline]
        pub const fn took_press(&mut self) -> bool {
            self.button.took_press()
        }

        /// Returns `true` once per release and clears the event.
        #[inline]
        pub const fn took_release(&mut self) -> bool {
            self.button.took_release()
        }

        /// Returns `true` once per long press and clears the event.
        #[inline]
        pub const fn took_hold(&mut self) -> bool {
            self.button.took_hold()
        }

        /// Returns how long the button has been held, or zero when released.
        #[inline]
        #[must_use]
        pub fn held_ms(&self) -> u32 {
            self.button.held_ms(Instant::now().as_millis())
        }

        /// Returns the raw state machine.
        #[inline]
        #[must_use]
        pub const fn state(&self) -> &Button {
            &self.button
        }
    }
}

#[cfg(all(feature = "gpio", feature = "timer", target_arch = "avr"))]
pub use pin::ButtonPin;
