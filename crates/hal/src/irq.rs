//! Global interrupt control.
//!
//! These helpers manipulate the AVR status register directly. They do not
//! allocate and do not call into any runtime.

use core::arch::asm;

/// Enables global interrupts.
///
/// # Side effects
///
/// Sets the I bit in `SREG`. Pending interrupts may run immediately after the
/// instruction.
#[inline(always)]
pub fn enable() {
    // SAFETY: `sei` only sets the global interrupt flag.
    unsafe { asm!("sei", options(nomem, nostack)) }
}

/// Disables global interrupts.
///
/// # Side effects
///
/// Clears the I bit in `SREG`. Already executing interrupt handlers continue.
#[inline(always)]
pub fn disable() {
    // SAFETY: `cli` only clears the global interrupt flag.
    unsafe { asm!("cli", options(nomem, nostack)) }
}

/// Returns `true` when global interrupts are enabled.
#[inline(always)]
pub fn are_enabled() -> bool {
    let sreg: u8;

    // SAFETY: reading `SREG` has no side effects.
    unsafe { asm!("in {}, 0x3f", out(reg) sreg, options(nomem, nostack, preserves_flags)) }

    sreg & 0x80 != 0
}

/// Runs `body` inside a critical section.
///
/// The previous interrupt state is restored afterwards, so nesting and calling
/// this from an interrupt handler are safe.
#[inline]
pub fn free<R>(body: impl FnOnce() -> R) -> R {
    let sreg: u8;

    // SAFETY: reading `SREG` has no side effects.
    unsafe { asm!("in {}, 0x3f", out(reg) sreg, options(nomem, nostack)) }

    disable();

    let result = body();

    // SAFETY: restoring the complete saved status register re-enables
    // interrupts exactly when they were enabled before the critical section.
    unsafe { asm!("out 0x3f, {}", in(reg) sreg, options(nomem, nostack)) }

    result
}
