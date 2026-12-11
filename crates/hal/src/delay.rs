//! Blocking software delays.
//!
//! [`delay`] is a busy wait: the CPU spins in an assembly loop and does no
//! useful work. Interrupts stay enabled, so interrupt handlers still run and
//! extend the wall-clock time, but every instruction the handler executes is
//! stolen from the main program. The requested duration is therefore a lower
//! bound on the wall-clock time, not an exact one.
//!
//! The resolution is one microsecond, matching [`Time`]. Cycles are derived
//! from [`CPU_HZ`] with an upward rounded division, so the loop is never
//! shorter than requested. No allocation and no floating point are involved.

use una_core::Time;

use crate::clock::CPU_HZ;

/// The largest piece of a delay converted to cycles at once.
///
/// At the highest supported clock of 20 MHz this is 1.2 million cycles, which
/// fits comfortably in a `u32` and keeps the cycle count well inside what
/// [`avr_device::asm::delay_cycles`] handles.
const MAX_CHUNK_US: u32 = 60_000;

/// Blocks for at least the requested duration.
///
/// Zero durations return immediately without touching any hardware. Longer
/// delays are split into chunks of at most 60 ms so the multiplication from
/// microseconds to cycles cannot overflow.
///
/// At 1 MHz this is exact to within the few cycles needed to enter and leave
/// the loop. At multiples of 1 MHz the conversion is exact; other clock
/// frequencies are rounded up to the next whole cycle per microsecond.
pub fn delay(time: Time) {
    let mut remaining = time.as_us();

    if remaining == 0 {
        return;
    }

    let cycles_per_us = CPU_HZ.div_ceil(1_000_000);

    while remaining > 0 {
        let chunk = if remaining > MAX_CHUNK_US {
            MAX_CHUNK_US
        } else {
            remaining
        };

        // At most 60_000 us multiplied by 20 cycles/us cannot overflow a u32.
        avr_device::asm::delay_cycles(chunk * cycles_per_us);

        remaining -= chunk;
    }
}
