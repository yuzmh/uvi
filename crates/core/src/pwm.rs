//! Pulse-width modulation on the timer compare channels.
//!
//! Each pin maps to a fixed timer and compare channel. The PWM frequency is a
//! property of the whole timer: all channels of one timer share the same time
//! base. Creating a second [`Pwm`] on the same timer with a different frequency,
//! or changing the frequency while another channel shares the timer, returns
//! [`Error::Conflict`].
//!
//! Timer0 is the millisecond time base when the `timer` feature is enabled, so
//! its PWM pins return [`Error::Conflict`] in that configuration. Timer1 is
//! also used by the `HwTimer` driver; do not drive a Timer1 PWM pin at the same
//! time.
//!
//! 8-bit timers (0 and 2) run in phase-correct PWM with `TOP = 255`, so their
//! frequency is `CPU / (2 * N * 256)`. 16-bit timers (1, 3, plus 4 and 5 on the
//! `ATmega2560`) run fast PWM mode 14 with `ICR` as `TOP`, picking the
//! prescaler with the least error. The `ATmega32U4` Timer4 is a 10-bit
//! high-speed timer with a fixed `TOP` of 1023, so its frequency is
//! `CPU / (N * 1024)` and its pins are 6 (`OC4D`) and 13 (`OC4A`).

use una_hal::clock::CPU_HZ;
use una_hal::irq;
use una_hal::pwm as hw;
use una_hal::timer_alloc;

use crate::arith::divmod_u32;
use crate::gpio::{Mode, Pin};
use crate::{Error, Frequency, Percent, Result};

/// Prescaler dividers and their `CS` clock-select values, fastest first.
const PRESCALERS: [(u32, u8); 5] = [(1, 1), (8, 2), (64, 3), (256, 4), (1024, 5)];

/// Number of timer/counter slots on the selected MCU.
const TIMER_SLOTS: usize = una_hal::timer_slots();

/// State shared by all live channels of one timer.
#[derive(Clone, Copy)]
struct Shared {
    /// The frequency last requested through the public API.
    requested: u32,
    /// The frequency the hardware actually produces for `requested`.
    actual: u32,
    /// The `TOP` value programmed for `requested`.
    top: u16,
    /// Number of live channels on this timer.
    channels: u8,
}

/// One entry per timer, in the reset state.
static mut SHARED: [Shared; TIMER_SLOTS] = [Shared {
    requested: 0,
    actual: 0,
    top: 0,
    channels: 0,
}; TIMER_SLOTS];

/// Returns the shared state of a timer.
///
/// Callers must hold an interrupt-free section, which guarantees that no two
/// references into the array are alive at the same time.
fn shared(timer: u8) -> &'static mut Shared {
    let index = usize::from(timer);
    let index = if index < TIMER_SLOTS { index } else { 0 };

    // SAFETY: the bounds check keeps the index in range, and the caller
    // excludes concurrent access to the array.
    unsafe { &mut *core::ptr::addr_of_mut!(SHARED[index]) }
}

/// Computes the clock select, `TOP` and actual frequency for `hz`.
fn compute(timer: u8, hz: u32) -> Result<(u8, u16, u32)> {
    if hz == 0 {
        return Err(Error::InvalidFrequency);
    }

    let cpu = CPU_HZ;

    if !hw::is_wide(timer) {
        // Timers without a TOP register have a fixed period. An 8-bit timer
        // uses phase-correct PWM (two timer clocks per step); the 10-bit
        // high-speed Timer4 of the ATmega32U4 uses single-slope fast PWM.
        let (top, period) = hw::fixed_timing(timer).ok_or(Error::InvalidFrequency)?;

        for &(divider, clock_select) in &PRESCALERS {
            let actual = divmod_u32(cpu, divider * period).0;

            if actual <= hz {
                return Ok((clock_select, top, actual));
            }
        }

        return Err(Error::InvalidFrequency);
    }

    let mut best: Option<(u32, u8, u16, u32)> = None;

    for &(divider, clock_select) in &PRESCALERS {
        // Fast PWM mode 14: TOP = CPU / (N * f) - 1, with 1..=65535.
        // A valid TOP needs at least two timer clocks per period, so skip
        // prescalers that are too fast before dividing by `hz`.
        let scaled = divmod_u32(cpu, divider).0;

        if scaled < hz.saturating_mul(2) {
            continue;
        }

        let base = divmod_u32(scaled, hz).0;

        for periods in [base, base.saturating_add(1)] {
            if !(2..=65_536).contains(&periods) {
                continue;
            }

            let Ok(top) = u16::try_from(periods - 1) else {
                continue;
            };
            let actual = divmod_u32(scaled, u32::from(top) + 1).0;
            let error = actual.abs_diff(hz);

            if best.is_none_or(|(best_error, ..)| error < best_error) {
                best = Some((error, clock_select, top, actual));
            }
        }
    }

    match best {
        Some((_, clock_select, top, actual)) => Ok((clock_select, top, actual)),
        None => Err(Error::InvalidFrequency),
    }
}

/// A PWM output on one timer compare channel.
///
/// The pin is configured as an output and owned by the driver. Creating the
/// handle programs the timer but leaves the output disconnected; call
/// [`Pwm::start`] to drive the pin.
#[derive(Debug)]
pub struct Pwm {
    _pin: Pin,
    timer: u8,
    channel: u8,
    freq: Frequency,
    duty: Percent,
    top: u16,
    wide: bool,
    compare: u16,
}

impl Pwm {
    /// Claims a PWM-capable pin and programs its timer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidPin`] for a pin without a compare channel,
    /// [`Error::InvalidFrequency`] when the timer cannot generate the request,
    /// and [`Error::Conflict`] when another channel owns the timer at a
    /// different frequency or when Timer0 is reserved by the `timer` feature.
    pub fn new(pin: Pin, freq: Frequency) -> Result<Self> {
        let (timer, channel) = hw::map(pin.number()).ok_or(Error::InvalidPin)?;

        #[cfg(feature = "timer")]
        if timer == 0 {
            return Err(Error::Conflict);
        }

        let mut pin = pin;
        pin.mode(Mode::Output)?;

        let hz = freq.as_hz();
        let (top, actual) = irq::free(|| {
            let state = shared(timer);

            if state.channels > 0 {
                if state.requested != hz {
                    return Err(Error::Conflict);
                }

                state.channels += 1;

                Ok((state.top, state.actual))
            } else {
                if !timer_alloc::claim(timer) {
                    return Err(Error::Conflict);
                }

                let (clock_select, top, actual) = match compute(timer, hz) {
                    Ok(settings) => settings,
                    Err(error) => {
                        timer_alloc::release(timer);
                        return Err(error);
                    }
                };

                hw::configure(timer, clock_select, top);

                state.requested = hz;
                state.actual = actual;
                state.top = top;
                state.channels = 1;

                Ok((top, actual))
            }
        })?;

        let pwm = Self {
            _pin: pin,
            timer,
            channel,
            freq: Frequency::from_hz(actual),
            duty: Percent::ZERO,
            top,
            wide: hw::is_wide(timer),
            compare: hw::compare_register(timer, channel).unwrap_or(0),
        };
        pwm.apply_duty();
        Ok(pwm)
    }

    /// Sets the duty cycle and writes the compare register.
    ///
    /// 0 drives no pulse and 100 drives the output high for the whole period.
    /// [`Percent`] is already bounded to `0..=100`, so this cannot fail.
    pub fn duty(&mut self, duty: Percent) {
        self.duty = duty;
        self.apply_duty();
    }

    /// Returns the last duty cycle set through [`Pwm::duty`].
    #[must_use]
    #[inline]
    pub const fn get_duty(&self) -> Percent {
        self.duty
    }

    /// Changes the timer frequency.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Conflict`] when another live channel shares the timer,
    /// because the change would affect it, and [`Error::InvalidFrequency`] when
    /// the frequency is out of range. On error the old frequency stays active.
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let hz = freq.as_hz();
        let timer = self.timer;

        let (top, actual) = irq::free(|| {
            let state = shared(timer);

            if state.channels > 1 {
                return Err(Error::Conflict);
            }

            let (clock_select, top, actual) = compute(timer, hz)?;
            hw::configure(timer, clock_select, top);

            state.requested = hz;
            state.actual = actual;
            state.top = top;

            Ok((top, actual))
        })?;

        self.freq = Frequency::from_hz(actual);
        self.top = top;
        self.apply_duty();
        Ok(())
    }

    /// Returns the actual timer frequency.
    ///
    /// The hardware rounds the requested value to the closest achievable timer
    /// setting.
    #[must_use]
    #[inline]
    pub const fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Connects the compare output and starts driving the pin.
    #[inline]
    pub fn start(&mut self) {
        hw::set_com(self.timer, self.channel, true);
    }

    /// Disconnects the compare output; other channels keep running.
    #[inline]
    pub fn stop(&mut self) {
        hw::set_com(self.timer, self.channel, false);
    }

    /// Converts the duty cycle into a compare value.
    fn compare_value(&self, duty: Percent) -> u16 {
        let percent = u32::from(duty.as_percent());
        let top = u32::from(self.top);

        let value = if self.wide {
            ((top + 1) * percent / 100).min(top)
        } else {
            (percent * top / 100).min(top)
        };

        u16::try_from(value).unwrap_or(u16::MAX)
    }

    /// Writes the stored duty cycle to the compare register.
    fn apply_duty(&self) {
        let value = self.compare_value(self.duty);

        if self.compare == 0 {
            hw::set_duty(self.timer, self.channel, value);
        } else {
            hw::set_duty_at(self.compare, self.wide, value);
        }
    }
}

impl Drop for Pwm {
    fn drop(&mut self) {
        hw::set_com(self.timer, self.channel, false);

        let timer = self.timer;
        irq::free(|| {
            let state = shared(timer);
            state.channels = state.channels.saturating_sub(1);

            if state.channels == 0 {
                state.requested = 0;
                state.actual = 0;
                state.top = 0;
                hw::stop(timer);
                timer_alloc::release(timer);
            }
        });
    }
}
