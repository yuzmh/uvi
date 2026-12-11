//! Pulse-width modulation through the AVR timer/counters.
//!
//! Each pin maps to a fixed timer and compare channel. The PWM frequency is a
//! property of the whole timer, not of a single pin: all channels of one timer
//! share the same frequency and time base. Creating a second [`Pwm`] on the
//! same timer with a different frequency, or changing the frequency while
//! other channels on that timer exist, returns [`Error::Conflict`].
//!
//! Timer0 is the 1 ms time base when the `timer` feature is enabled, so its PWM
//! pins return [`Error::Conflict`] in that configuration. Timer1 is also used
//! by [`crate::time::HwTimer`]; do not drive a Timer1 PWM pin at the same time.
//!
//! 8-bit timers (0 and 2) run in phase-correct PWM with `TOP = 255`, so their
//! frequency is `CPU / (2 * N * 256)`. 16-bit timers (1, 3, 4 and 5) run fast
//! PWM mode 14 with `ICR` as `TOP`, picking the prescaler with the least error.

#[cfg(not(feature = "gpio"))]
compile_error!("the `pwm` feature requires the `gpio` feature");

use crate::clock::Clock;
use crate::gpio::{Mode, Pin};
use crate::interrupts;
use crate::pac::device::{TC0, TC1, TC2};

#[cfg(feature = "atmega2560")]
use crate::pac::device::{TC3, TC4, TC5};

use una_core::{Error, Frequency, Percent, Result};

/// Prescaler dividers and their `CS` register values, fastest first.
const PRESCALERS: [(u32, u8); 5] = [(1, 1), (8, 2), (64, 3), (256, 4), (1024, 5)];

/// Number of timer/counter instances on the selected MCU.
#[cfg(feature = "atmega328p")]
const TIMER_SLOTS: usize = 3;

/// Number of timer/counter instances on the selected MCU.
#[cfg(feature = "atmega2560")]
const TIMER_SLOTS: usize = 6;

#[derive(Clone, Copy)]
enum Channel {
    A,
    B,
    #[cfg(feature = "atmega2560")]
    C,
}

impl Channel {
    const fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
            #[cfg(feature = "atmega2560")]
            Self::C => 2,
        }
    }

    const fn com(self) -> (u8, u8) {
        let shift = 6 - 2 * self.index() as u8;
        (0b11 << shift, 0b10 << shift)
    }
}

#[rustfmt::skip]
struct Regs { tccra: *mut u8, tccrb: *mut u8, ocr: [*mut u8; 3], icr: *mut u8 }

fn addr<T>(reg: &T) -> *mut u8 {
    reg as *const T as *mut u8
}

#[rustfmt::skip]
macro_rules! timer8 {
    ($tc:ty, $a:ident, $b:ident, $oa:ident, $ob:ident) => {{
        // SAFETY: `<$tc>::ptr()` is the fixed data-space address of the timer.
        let r = unsafe { &*<$tc>::ptr() };
        Regs { tccra: addr(r.$a()), tccrb: addr(r.$b()), ocr: [addr(r.$oa()), addr(r.$ob()), core::ptr::null_mut()], icr: core::ptr::null_mut() }
    }};
}

#[rustfmt::skip]
macro_rules! timer16 {
    ($tc:ty, $a:ident, $b:ident, $icr:ident, [$($ocr:ident),+]) => {{
        // SAFETY: `<$tc>::ptr()` is the fixed data-space address of the timer.
        let r = unsafe { &*<$tc>::ptr() };
        let mut ocr = [core::ptr::null_mut(); 3];
        let mut i = 0;
        $(ocr[i] = addr(r.$ocr()); i += 1;)+
        Regs { tccra: addr(r.$a()), tccrb: addr(r.$b()), ocr, icr: addr(r.$icr()) }
    }};
}

fn timer_regs(timer: u8) -> Regs {
    #[cfg(feature = "atmega328p")]
    match timer {
        0 => timer8!(TC0, tccr0a, tccr0b, ocr0a, ocr0b),
        1 => timer16!(TC1, tccr1a, tccr1b, icr1, [ocr1a, ocr1b]),
        _ => timer8!(TC2, tccr2a, tccr2b, ocr2a, ocr2b),
    }

    #[cfg(feature = "atmega2560")]
    match timer {
        0 => timer8!(TC0, tccr0a, tccr0b, ocr0a, ocr0b),
        1 => timer16!(TC1, tccr1a, tccr1b, icr1, [ocr1a, ocr1b]),
        2 => timer8!(TC2, tccr2a, tccr2b, ocr2a, ocr2b),
        3 => timer16!(TC3, tccr3a, tccr3b, icr3, [ocr3a, ocr3b, ocr3c]),
        4 => timer16!(TC4, tccr4a, tccr4b, icr4, [ocr4a, ocr4b, ocr4c]),
        _ => timer16!(TC5, tccr5a, tccr5b, icr5, [ocr5a, ocr5b, ocr5c]),
    }
}

impl Regs {
    fn update(&self, ptr: *mut u8, f: impl FnOnce(u8) -> u8) {
        // SAFETY: `ptr` is a valid MMIO byte and callers serialize access
        // through an interrupt-free section.
        unsafe {
            let bits = core::ptr::read_volatile(ptr);
            core::ptr::write_volatile(ptr, f(bits));
        }
    }
}

const fn is_wide(timer: u8) -> bool {
    matches!(timer, 1 | 3 | 4 | 5)
}

/// Computes the clock select, `TOP`, and actual frequency for `hz`.
fn compute(timer: u8, hz: u32) -> Result<(u8, u16, u32)> {
    if hz == 0 {
        return Err(Error::InvalidFrequency);
    }

    let cpu = Clock::cpu().as_hz();
    let wide = is_wide(timer);
    let mut best: Option<(u32, u8, u16, u32)> = None;

    for &(divider, clock_select) in PRESCALERS.iter() {
        if !wide {
            // Phase-correct PWM with TOP = 255: f = CPU / (2 * N * 256).
            // Take the fastest setting whose actual frequency does not exceed
            // the request.
            let divisor = 2 * divider * 256;
            let actual = cpu / divisor;

            if actual <= hz {
                return Ok((clock_select, 255, actual));
            }
        } else {
            // Fast PWM mode 14: TOP = CPU / (N * f) - 1, with 1..=65535.
            // Try both rounding neighbours so the smallest error wins.
            let scaled = cpu / divider;
            let base = scaled / hz;

            for periods in [base, base.saturating_add(1)] {
                if !(2..=65_536).contains(&periods) {
                    continue;
                }

                let top = (periods - 1) as u16;
                let actual = scaled / (top as u32 + 1);
                let error = actual.abs_diff(hz);

                if best.is_none_or(|(best_error, _, _, _)| error < best_error) {
                    best = Some((error, clock_select, top, actual));
                }
            }
        }
    }

    match best {
        Some((_, clock_select, top, actual)) if wide => Ok((clock_select, top, actual)),
        _ => Err(Error::InvalidFrequency),
    }
}

fn apply(timer: u8, clock_select: u8, top: u16) {
    let regs = timer_regs(timer);
    let wide = is_wide(timer);
    let wgm = if wide { 0b10 } else { 0b01 };

    interrupts::free(|| {
        // WGM = 14 (fast PWM, ICR as TOP) or WGM = 1 (phase correct, TOP 0xFF).
        regs.update(regs.tccra, |a| (a & 0b1111_1100) | wgm);
        if wide {
            regs.update(regs.tccrb, |b| {
                (b & 0b1110_0000) | 0b0001_1000 | clock_select
            });
            // SAFETY: `icr` is a valid 16-bit TOP register and interrupts are
            // disabled, so the two byte writes stay together.
            unsafe { core::ptr::write_volatile(regs.icr as *mut u16, top) }
        } else {
            regs.update(regs.tccrb, |b| (b & 0b1111_0111) | clock_select);
        }
    });
}

fn set_com(timer: u8, channel: Channel, enabled: bool) {
    let regs = timer_regs(timer);
    let (mask, value) = channel.com();
    let set = if enabled { value } else { 0 };

    interrupts::free(|| regs.update(regs.tccra, |a| (a & !mask) | set));
}

#[derive(Clone, Copy)]
struct Shared {
    requested: u32,
    actual: u32,
    top: u16,
    channels: u8,
}

#[rustfmt::skip]
static mut SHARED: [Shared; TIMER_SLOTS] = [Shared { requested: 0, actual: 0, top: 0, channels: 0 }; TIMER_SLOTS];

/// Returns the shared state of a timer.
///
/// Callers must hold an interrupt-free section, which guarantees that no two
/// references into the array are alive at the same time.
fn shared(timer: u8) -> &'static mut Shared {
    // SAFETY: the index is in range and the caller excludes concurrent access.
    unsafe { &mut *core::ptr::addr_of_mut!(SHARED[timer as usize % TIMER_SLOTS]) }
}

macro_rules! pins {
    ($number:expr; $($pin:expr => ($timer:expr, $channel:ident)),+ $(,)?) => {
        match $number {
            $($pin => Ok(($timer, Channel::$channel)),)+
            _ => Err(Error::InvalidPin),
        }
    };
}

fn pin_map(number: u8) -> Result<(u8, Channel)> {
    #[cfg(feature = "atmega328p")]
    #[rustfmt::skip]
    return pins!(number;
        3 => (2, B), 5 => (0, B), 6 => (0, A),
        9 => (1, A), 10 => (1, B), 11 => (2, A));

    #[cfg(feature = "atmega2560")]
    #[rustfmt::skip]
    return pins!(number;
        2 => (3, B), 3 => (3, C), 4 => (0, B), 5 => (3, A),
        6 => (4, A), 7 => (4, B), 8 => (4, C), 9 => (2, B),
        10 => (2, A), 11 => (1, A), 12 => (1, B), 13 => (0, A),
        44 => (5, C), 45 => (5, B), 46 => (5, A));
}

/// A PWM output on one timer compare channel.
///
/// The pin is configured as an output and owned by the driver. Creating the
/// handle configures the timer but leaves the output disconnected; call
/// [`Pwm::start`] to drive the pin.
#[rustfmt::skip]
pub struct Pwm { _pin: Pin, timer: u8, channel: Channel, freq: Frequency, duty: Percent, top: u16, wide: bool }

impl Pwm {
    /// Claims a PWM-capable pin and configures its timer.
    ///
    /// Returns [`Error::InvalidPin`] for a pin without a compare channel,
    /// [`Error::InvalidFrequency`] when the timer cannot generate the request,
    /// and [`Error::Conflict`] when another channel owns the timer at a
    /// different frequency or when Timer0 is reserved by the `timer` feature.
    pub fn new(pin: Pin, freq: Frequency) -> Result<Self> {
        let (timer, channel) = pin_map(pin.number())?;

        #[cfg(feature = "timer")]
        if timer == 0 {
            return Err(Error::Conflict);
        }

        let mut pin = pin;
        pin.mode(Mode::Output)?;

        let hz = freq.as_hz();
        let (top, actual) = interrupts::free(|| {
            let state = shared(timer);

            if state.channels > 0 {
                if state.requested != hz {
                    return Err(Error::Conflict);
                }

                state.channels += 1;

                Ok((state.top, state.actual))
            } else {
                let (clock_select, top, actual) = compute(timer, hz)?;
                apply(timer, clock_select, top);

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
            wide: is_wide(timer),
        };
        pwm.apply_duty();
        Ok(pwm)
    }

    /// Sets the duty cycle and writes the compare register.
    ///
    /// 0 drives no pulse and 100 drives the output high for the whole period.
    pub fn duty(&mut self, duty: Percent) -> Result<()> {
        self.duty = duty;
        self.apply_duty();
        Ok(())
    }

    /// Returns the last duty cycle set through [`Pwm::duty`].
    pub fn get_duty(&self) -> Percent {
        self.duty
    }

    /// Changes the timer frequency.
    ///
    /// Returns [`Error::Conflict`] when another live channel shares the timer,
    /// because the change would affect it, and [`Error::InvalidFrequency`] when
    /// the frequency is out of range. On error the old frequency stays active.
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let hz = freq.as_hz();
        let timer = self.timer;

        let (top, actual) = interrupts::free(|| {
            let state = shared(timer);

            if state.channels > 1 {
                return Err(Error::Conflict);
            }

            let (clock_select, top, actual) = compute(timer, hz)?;
            apply(timer, clock_select, top);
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
    /// The hardware rounds the requested value to the closest achievable
    /// timer setting.
    pub fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Connects the compare output and starts driving the pin.
    pub fn start(&mut self) {
        set_com(self.timer, self.channel, true);
    }

    /// Disconnects the compare output; other channels keep running.
    pub fn stop(&mut self) {
        set_com(self.timer, self.channel, false);
    }

    fn apply_duty(&self) {
        let percent = self.duty.as_percent() as u32;
        let value = if self.wide {
            (((self.top as u32 + 1) * percent) / 100).min(self.top as u32) as u16
        } else {
            (percent * 255 / 100) as u16
        };
        let regs = timer_regs(self.timer);
        let ptr = regs.ocr[self.channel.index()];

        if self.wide {
            interrupts::free(|| {
                // SAFETY: `ptr` is a valid 16-bit compare register and the
                // critical section keeps the two byte writes together.
                unsafe { core::ptr::write_volatile(ptr as *mut u16, value) }
            });
        } else {
            // SAFETY: `ptr` is a valid 8-bit compare register.
            unsafe { core::ptr::write_volatile(ptr, value as u8) };
        }
    }
}

impl Drop for Pwm {
    fn drop(&mut self) {
        set_com(self.timer, self.channel, false);
        let timer = self.timer;

        interrupts::free(|| {
            let state = shared(timer);
            state.channels = state.channels.saturating_sub(1);

            if state.channels == 0 {
                state.requested = 0;
                state.actual = 0;
                state.top = 0;
                let mask = if is_wide(timer) {
                    0b1110_0000
                } else {
                    0b1111_1000
                };
                let regs = timer_regs(timer);
                regs.update(regs.tccrb, |b| b & mask);
            }
        });
    }
}
