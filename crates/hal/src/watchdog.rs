//! Raw watchdog register operations.
//!
//! The watchdog resets the MCU when it is enabled and not fed within its
//! timeout. Timeouts come from the independent 128 kHz watchdog oscillator, so
//! they keep running in every sleep mode and while the main clock is stopped.
//! The oscillator is not calibrated, so the periods are nominal.
//!
//! Configuration changes require the timed `WDCE`/`WDE` unlock sequence, which
//! stays in this module. The API works on raw `WDTCSR` bits; prescaler encoding
//! and timeout policy live in `una-core`.

use crate::irq;
use crate::pac::device::WDT;
use crate::pac::device::wdt::RegisterBlock;
use avr_device::asm::wdr;

/// `WDE` bit of `WDTCSR`: arms the reset output.
pub const WDE: u8 = 1 << 3;

/// `WDCE` bit of `WDTCSR`: unlocks the timed configuration change.
pub const WDCE: u8 = 1 << 4;

/// `WDIE` bit of `WDTCSR`: enables the watchdog interrupt.
pub const WDIE: u8 = 1 << 6;

/// The unlock value written before a configuration change: `WDCE | WDE`.
const UNLOCK: u8 = WDCE | WDE;

/// Returns the raw `WDTCSR` value.
#[must_use]
pub fn read() -> u8 {
    registers().wdtcsr().read().bits()
}

/// Programs `bits` into `WDTCSR` exactly through the timed unlock sequence.
///
/// `bits` must only contain prescaler bits and the [`WDE`]/[`WDIE`] control
/// bits. Pass `0` to disable both the reset output and the interrupt mode.
pub fn config(bits: u8) {
    irq::free(|| unlocked(bits));
}

/// Programs `bits` into `WDTCSR` and keeps the current `WDIE` setting.
///
/// `bits` must only contain prescaler bits and, optionally, [`WDE`]. The
/// watchdog interrupt mode is left untouched, so an interrupt handler that
/// enabled `WDIE` keeps working. Use [`config`] to write the register exactly,
/// including clearing `WDIE`.
pub fn set(bits: u8) {
    irq::free(|| {
        let current = read();
        unlocked((bits & !WDIE) | (current & WDIE));
    });
}

/// Restarts the watchdog countdown.
///
/// Emits the `wdr` instruction and acts as a compiler barrier, so it is not
/// moved across surrounding memory accesses.
#[inline]
pub fn feed() {
    wdr();
}

/// Performs the timed `WDTCSR` change.
///
/// Must run inside [`irq::free`] so the two writes are not separated by an
/// interrupt.
fn unlocked(value: u8) {
    // The unlock value and the new configuration must be written back to back:
    // the datasheet allows at most four CPU cycles between them. Expressing the
    // sequence as inline assembly keeps the compiler from recomputing the
    // register value between the two stores, which it otherwise does because
    // both values are volatile.
    //
    // SAFETY: both stores target the fixed `WDTCSR` data address. `value` only
    // contains validated prescaler bits and the `WDE`/`WDIE` control bits.
    // `r24`, `r30`, and `r31` are declared as clobbered, and interrupts are
    // disabled by the caller, so no handler runs between the stores.
    let address = WDT::ptr() as usize;
    let [lo, hi] = address.to_le_bytes();
    unsafe {
        core::arch::asm!(
            "mov r30, {lo}",
            "mov r31, {hi}",
            "ldi r24, {unlock}",
            "st Z, r24",
            "mov r24, {value}",
            "st Z, r24",
            lo = in(reg) lo,
            hi = in(reg) hi,
            unlock = const UNLOCK,
            value = in(reg) value,
            out("r24") _,
            out("r30") _,
            out("r31") _,
            options(nostack, preserves_flags)
        );
    }
}

/// Returns the watchdog register block.
const fn registers() -> &'static RegisterBlock {
    // SAFETY: the watchdog register block is a fixed memory-mapped peripheral.
    // All accesses go through the PAC's volatile register operations.
    unsafe { &*WDT::ptr() }
}
