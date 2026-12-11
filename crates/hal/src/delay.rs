//! Raw blocking delay.

use avr_device::asm::delay_cycles;

use crate::clock::CPU_HZ;

/// The largest piece of a delay converted to cycles at once.
const MAX_CHUNK_US: u32 = 60_000;

/// Blocks for at least `us` microseconds.
#[inline]
pub fn delay_us(us: u32) {
    let mut remaining = us;
    let cycles_per_us = CPU_HZ.div_ceil(1_000_000);

    while remaining > 0 {
        let chunk = remaining.min(MAX_CHUNK_US);

        delay_cycles(chunk * cycles_per_us);
        remaining -= chunk;
    }
}
