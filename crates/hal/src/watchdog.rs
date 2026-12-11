//! Watchdog timer control.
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

use crate::interrupts;
use crate::pac::device::WDT;
use crate::pac::device::wdt::RegisterBlock;
use avr_device::asm::wdr;
use una_core::{Error, Result, Time};

/// Written to `WDTCSR` to enable the reset output.
const WDE: u8 = 1 << 3;

/// High prescaler bit; the low three bits live in the `WDPL` field.
const WDPH: u8 = 1 << 5;

/// Prescaler bits in the low three positions of `WDTCSR`.
const WDP_MASK: u8 = 0b0000_0111;

/// The unlock value written before a configuration change: `WDCE | WDE`.
const UNLOCK: u8 = (1 << 4) | WDE;

/// Watchdog interrupt enable. The driver does not use interrupt mode, but keeps
/// the bit when it was set by other code.
const WDIE: u8 = 1 << 6;

/// A watchdog timer configuration.
///
/// The value returned by [`Watchdog::new`] is not started; call
/// [`Watchdog::start`] to arm the reset output.
#[derive(Clone, Copy, Debug)]
pub struct Watchdog {
    /// Prescaler bits in their final `WDTCSR` positions (`WDPL` and `WDPH`).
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
        Self::change(self.prescaler | WDE);
    }

    /// Restarts the watchdog countdown.
    ///
    /// Call this regularly from the main loop. Emits the `wdr` instruction and
    /// is an optimization barrier, so it is not moved across surrounding
    /// memory accesses.
    #[inline(always)]
    pub fn feed(&mut self) {
        wdr();
    }

    /// Stops the watchdog and disables both its reset output and its interrupt
    /// mode.
    ///
    /// Stopping the watchdog removes the only protection against a hung
    /// program, so only do this while the system is deliberately quiescent or
    /// before entering a reset. A stopped watchdog cannot recover the MCU from a
    /// fault.
    pub fn stop(&mut self) {
        interrupts::free(|| Self::unlocked(self.prescaler, false));
    }

    /// Returns the timeout currently configured.
    ///
    /// The value is nominal; see the module documentation on oscillator
    /// accuracy.
    #[inline(always)]
    pub fn get_timeout(&self) -> Time {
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

        interrupts::free(|| {
            let running = registers().wdtcsr().read().wde().bit_is_set();
            Self::unlocked(prescaler | if running { WDE } else { 0 }, true);
        });

        Ok(())
    }

    /// Writes `WDTCSR` through the timed change sequence.
    ///
    /// `value` must only contain the prescaler bits and, optionally, `WDE`.
    /// When `preserve_wdie` is set, the current `WDIE` bit is kept.
    fn change(value: u8) {
        interrupts::free(|| Self::unlocked(value, true));
    }

    /// Performs the timed `WDTCSR` change.
    ///
    /// Must run inside [`interrupts::free`] so the two writes are not separated
    /// by an interrupt.
    fn unlocked(value: u8, preserve_wdie: bool) {
        let current = registers().wdtcsr().read().bits();
        let value = if preserve_wdie {
            value | (current & WDIE)
        } else {
            value & !WDIE
        };

        // The unlock value and the new configuration must be written back to
        // back: the datasheet allows at most four CPU cycles between them.
        // Expressing the sequence as inline assembly keeps the compiler from
        // recomputing the register value between the two stores, which it
        // otherwise does because both values are volatile.
        //
        // SAFETY: both stores target the fixed `WDTCSR` data address. `value`
        // only contains validated prescaler bits, the `WDE` bit, and the
        // previously read `WDIE` bit. `Z` and `r24` are declared as clobbered,
        // and interrupts are disabled by the caller, so no handler runs between
        // the stores.
        let address = WDT::ptr() as usize as u16;
        unsafe {
            core::arch::asm!(
                "mov r30, {lo}",
                "mov r31, {hi}",
                "ldi r24, {unlock}",
                "st Z, r24",
                "mov r24, {value}",
                "st Z, r24",
                lo = in(reg) (address & 0xff) as u8,
                hi = in(reg) (address >> 8) as u8,
                unlock = const UNLOCK,
                value = in(reg) value,
                out("r24") _,
                out("r30") _,
                out("r31") _,
                options(nostack, preserves_flags)
            );
        }
    }
}

/// Maps a timeout to the smallest supported prescaler that covers it.
fn select(timeout: Time) -> Result<u8> {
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

/// Moves a prescaler index (0..=9) into the `WDPL`/`WDPH` register positions.
fn encode(index: u8) -> u8 {
    (index & WDP_MASK) | if index & 0x08 != 0 { WDPH } else { 0 }
}

/// Extracts the prescaler index (0..=9) from the register bits.
fn decode(prescaler: u8) -> u8 {
    (prescaler & WDP_MASK) | if prescaler & WDPH != 0 { 0x08 } else { 0 }
}

/// Returns the nominal timeout for the stored prescaler bits.
fn timeout_for(prescaler: u8) -> Time {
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

/// Returns the watchdog register block.
fn registers() -> &'static RegisterBlock {
    // SAFETY: the watchdog register block is a fixed memory-mapped peripheral.
    // All accesses go through the PAC's volatile register operations.
    unsafe { &*WDT::ptr() }
}
