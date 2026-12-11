//! Stepper motor helpers.
//!
//! [`Stepper`] drives a four-wire unipolar stepper through a transistor array
//! or driver board. [`StepDir`] drives a step/direction driver such as an
//! A4988 or DRV8825. Both are blocking: the delay per step is passed in, so the
//! caller controls the speed and can keep the loop responsive.

use crate::gpio::{Mode, Pin};
use crate::{Result, Time, delay};

/// Two-phase full-step sequence.
const FULL_STEPS: [[bool; 4]; 4] = [
    [true, true, false, false],
    [false, true, true, false],
    [false, false, true, true],
    [true, false, false, true],
];

/// Half-step sequence; every other entry energizes a single phase.
const HALF_STEPS: [[bool; 4]; 8] = [
    [true, false, false, false],
    [true, true, false, false],
    [false, true, false, false],
    [false, true, true, false],
    [false, false, true, false],
    [false, false, true, true],
    [false, false, false, true],
    [true, false, false, true],
];

/// A four-wire unipolar stepper driver.
#[derive(Debug)]
pub struct Stepper {
    pins: [Pin; 4],
    phase: u8,
    half_step: bool,
    position: i32,
    released: bool,
}

impl Stepper {
    /// Configures the four phase pins as outputs and releases the coils.
    ///
    /// The pin order is the driver order: `IN1`, `IN2`, `IN3`, `IN4`.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`Pin::mode`], such as [`Error::PinInUse`].
    pub fn new(mut pins: [Pin; 4]) -> Result<Self> {
        for pin in &mut pins {
            pin.mode(Mode::Output)?;
            pin.low();
        }

        Ok(Self {
            pins,
            phase: 0,
            half_step: false,
            position: 0,
            released: true,
        })
    }

    /// Selects half stepping instead of two-phase full stepping.
    #[inline]
    pub const fn set_half_step(&mut self, enabled: bool) {
        self.half_step = enabled;
    }

    /// Returns `true` when half stepping is selected.
    #[inline]
    #[must_use]
    pub const fn is_half_step(&self) -> bool {
        self.half_step
    }

    /// Returns the signed step position.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> i32 {
        self.position
    }

    /// Energizes the next phase without waiting.
    #[inline]
    pub fn step(&mut self, forward: bool) {
        let count = if self.half_step { 8 } else { 4 };

        self.phase = if forward {
            (self.phase + 1) % count
        } else {
            (self.phase + count - 1) % count
        };

        self.apply();
        self.position = if forward {
            self.position.saturating_add(1)
        } else {
            self.position.saturating_sub(1)
        };
        self.released = false;
    }

    /// Takes `steps` steps, waiting `period` between each step.
    ///
    /// A negative count runs backwards. A zero `period` steps as fast as the
    /// CPU allows, which is rarely useful for a real motor.
    pub fn step_blocking(&mut self, steps: i32, period: Time) {
        let forward = steps >= 0;

        for _ in 0..steps.unsigned_abs() {
            self.step(forward);
            delay::delay(period);
        }
    }

    /// Turns every coil off and rewinds the phase sequence.
    ///
    /// The rotor is no longer held; call [`Stepper::step`] to re-energize it.
    #[inline]
    pub fn release(&mut self) {
        for pin in &mut self.pins {
            pin.low();
        }

        self.phase = 0;
        self.released = true;
    }

    /// Returns `true` when the coils are released.
    #[inline]
    #[must_use]
    pub const fn is_released(&self) -> bool {
        self.released
    }

    /// Returns the four phase pins.
    #[inline]
    #[must_use]
    pub const fn pins(&self) -> &[Pin; 4] {
        &self.pins
    }

    /// Writes one phase pattern to the pins.
    fn apply(&mut self) {
        let index = usize::from(self.phase);
        let pattern = if self.half_step {
            HALF_STEPS[index % HALF_STEPS.len()]
        } else {
            FULL_STEPS[index % FULL_STEPS.len()]
        };

        for (pin, level) in self.pins.iter_mut().zip(pattern) {
            pin.write(level);
        }
    }
}

/// A step/direction driver.
#[derive(Debug)]
pub struct StepDir {
    step: Pin,
    direction: Pin,
    position: i32,
}

impl StepDir {
    /// Configures the step and direction pins as outputs.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`Pin::mode`], such as [`Error::PinInUse`].
    pub fn new(mut step: Pin, mut direction: Pin) -> Result<Self> {
        step.mode(Mode::Output)?;
        direction.mode(Mode::Output)?;
        step.low();
        direction.low();

        Ok(Self {
            step,
            direction,
            position: 0,
        })
    }

    /// Returns the signed step position.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> i32 {
        self.position
    }

    /// Emits one step pulse without waiting between steps.
    ///
    /// The pulse is two microseconds wide, the usual minimum for a step/dir
    /// driver.
    #[inline]
    pub fn step(&mut self, forward: bool) {
        self.direction.write(forward);
        self.step.high();
        delay::delay(Time::from_us(2));
        self.step.low();

        self.position = if forward {
            self.position.saturating_add(1)
        } else {
            self.position.saturating_sub(1)
        };
    }

    /// Takes `steps` steps at one step per `period`.
    ///
    /// A negative count runs backwards. The pulse width is included in the
    /// period.
    pub fn step_blocking(&mut self, steps: i32, period: Time) {
        let forward = steps >= 0;
        let wait = period.as_us().saturating_sub(2);

        for _ in 0..steps.unsigned_abs() {
            self.direction.write(forward);
            self.step.high();
            delay::delay(Time::from_us(2));
            self.step.low();
            delay::delay(Time::from_us(wait));

            self.position = if forward {
                self.position.saturating_add(1)
            } else {
                self.position.saturating_sub(1)
            };
        }
    }
}
