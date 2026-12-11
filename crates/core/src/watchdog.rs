//! High-level watchdog driver.
//!
//! The watchdog resets the MCU when it is enabled and not fed within its
//! timeout. Timeouts are derived from the independent watchdog oscillator, not
//! from the CPU clock, so they keep running in every sleep mode and are
//! available while the main clock is stopped.
//!
//! # Oscillator accuracy
//!
//! The watchdog oscillator is not calibrated. Its nominal frequency is 128 kHz,
//! so every timeout is an approximation; the 8 s setting is the most sensitive
//! to supply voltage and temperature. Do not use the watchdog for precise
//! timing.
//!
//! This driver only uses the reset output. If other code enabled the watchdog
//! interrupt mode (`WDIE`), that bit is preserved when the configuration is
//! changed.

use una_hal::irq;
use una_hal::watchdog as hw;

use crate::{Error, Result, Time};

/// High prescaler bit; the low three bits live in the `WDPL` field.
const WDP3: u8 = 1 << 5;

/// Prescaler bits in the low three positions of `WDTCSR`.
const WDP_MASK: u8 = 0b0000_0111;

/// A watchdog timer configuration.
///
/// The value returned by [`Watchdog::new`] is not started; call
/// [`Watchdog::start`] to arm the reset output.
#[derive(Clone, Copy, Debug)]
pub struct Watchdog {
    /// Prescaler bits in their final `WDTCSR` positions (`WDPL` and `WDP3`).
    prescaler: u8,
}

impl Watchdog {
    /// Creates a stopped watchdog with the smallest timeout that is at least
    /// `timeout`.
    ///
    /// A zero duration selects the shortest setting. The watchdog is not
    /// enabled, so the caller must still call [`Watchdog::start`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] when `timeout` is longer than 8 s.
    pub fn new(timeout: Time) -> Result<Self> {
        Ok(Self {
            prescaler: encode(select(timeout)?),
        })
    }

    /// Starts the watchdog and arms its reset output.
    ///
    /// The timeout configured at construction or by [`Watchdog::timeout`]
    /// applies. If the watchdog does not receive [`Watchdog::feed`] within that
    /// time, the MCU resets.
    pub fn start(&mut self) {
        hw::set(self.prescaler | hw::WDE);
    }

    /// Restarts the watchdog countdown.
    ///
    /// Call this regularly from the main loop.
    #[inline]
    pub fn feed(&mut self) {
        hw::feed();
    }

    /// Stops the watchdog and disables both its reset output and its interrupt
    /// mode.
    ///
    /// Stopping the watchdog removes the only protection against a hung
    /// program, so only do this while the system is deliberately quiescent or
    /// before entering a reset. A stopped watchdog cannot recover the MCU from a
    /// fault.
    pub fn stop(&mut self) {
        hw::config(0);
    }

    /// Returns the timeout currently configured.
    ///
    /// The value is nominal; see the module documentation on oscillator
    /// accuracy.
    #[must_use]
    pub const fn get_timeout(&self) -> Time {
        timeout_for(self.prescaler)
    }

    /// Changes the timeout, keeping a running watchdog running.
    ///
    /// The new timeout is also retained for a later [`Watchdog::start`]. This
    /// call does not feed the timer, so the remaining time of the previous
    /// countdown is reused.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] when `timeout` is longer than 8 s.
    pub fn timeout(&mut self, timeout: Time) -> Result<()> {
        let prescaler = encode(select(timeout)?);
        self.prescaler = prescaler;

        irq::free(|| {
            let running = hw::read() & hw::WDE != 0;
            hw::set(prescaler | if running { hw::WDE } else { 0 });
        });

        Ok(())
    }
}

/// Maps a timeout to the smallest supported prescaler that covers it.
const fn select(timeout: Time) -> Result<u8> {
    let us = timeout.as_us();

    let index = if us <= 16_000 {
        0
    } else if us <= 32_000 {
        1
    } else if us <= 64_000 {
        2
    } else if us <= 125_000 {
        3
    } else if us <= 250_000 {
        4
    } else if us <= 500_000 {
        5
    } else if us <= 1_000_000 {
        6
    } else if us <= 2_000_000 {
        7
    } else if us <= 4_000_000 {
        8
    } else if us <= 8_000_000 {
        9
    } else {
        return Err(Error::InvalidArgument);
    };

    Ok(index)
}

/// Moves a prescaler index (0..=9) into the `WDPL`/`WDP3` register positions.
const fn encode(index: u8) -> u8 {
    (index & WDP_MASK) | if index & 0x08 != 0 { WDP3 } else { 0 }
}

/// Extracts the prescaler index (0..=9) from the register bits.
const fn decode(prescaler: u8) -> u8 {
    (prescaler & WDP_MASK) | if prescaler & WDP3 != 0 { 0x08 } else { 0 }
}

/// Returns the nominal timeout for the stored prescaler bits.
const fn timeout_for(prescaler: u8) -> Time {
    match decode(prescaler) {
        0 => Time::from_ms(16),
        1 => Time::from_ms(32),
        2 => Time::from_ms(64),
        3 => Time::from_ms(125),
        4 => Time::from_ms(250),
        5 => Time::from_ms(500),
        6 => Time::from_ms(1_000),
        7 => Time::from_ms(2_000),
        8 => Time::from_ms(4_000),
        _ => Time::from_ms(8_000),
    }
}
