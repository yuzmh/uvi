//! Cooperative claim of timer/counter blocks.
//!
//! Several high-level drivers need a whole timer rather than a single compare
//! channel: [`Pwm`](crate::pwm) when it programs a time base, the servo bank,
//! and the hardware timer counter. [`claim`] reserves a timer for the caller and
//! [`release`] gives it back, so two drivers cannot silently reprogram the same
//! registers.
//!
//! The registry is a single byte; timers `0..=7` are supported, which covers
//! every device in the framework.

use crate::irq;

/// Bit set of claimed timers.
static mut CLAIMED: u8 = 0;

/// Claims timer `id`.
///
/// Returns `false` when the id is out of range or the timer is already owned.
#[inline]
#[must_use]
pub fn claim(id: u8) -> bool {
    if id > 7 {
        return false;
    }

    irq::free(|| {
        // SAFETY: the byte is only read and written with interrupts disabled.
        let mask = 1 << id;

        if unsafe { CLAIMED } & mask != 0 {
            false
        } else {
            // SAFETY: see above.
            unsafe { CLAIMED |= mask };
            true
        }
    })
}

/// Releases timer `id`.
///
/// Releasing a timer that is not claimed is harmless.
#[inline]
pub fn release(id: u8) {
    if id > 7 {
        return;
    }

    irq::free(|| {
        // SAFETY: the byte is only read and written with interrupts disabled.
        unsafe { CLAIMED &= !(1 << id) };
    });
}

/// Returns `true` when timer `id` is claimed.
#[inline]
#[must_use]
pub fn is_claimed(id: u8) -> bool {
    if id > 7 {
        return false;
    }

    irq::free(|| {
        // SAFETY: the byte is only read with interrupts disabled.
        unsafe { CLAIMED & (1 << id) != 0 }
    })
}
