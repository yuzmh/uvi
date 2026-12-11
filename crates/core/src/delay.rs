//! Blocking delays expressed in typed time units.

use crate::Time;

/// Blocks for at least `time`.
///
/// Interrupts remain enabled, so handlers still run and extend the wall-clock
/// delay. The loop is a busy wait and uses no timers.
#[inline]
pub fn delay(time: Time) {
    una_hal::delay::delay_us(time.as_us());
}
