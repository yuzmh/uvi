//! Compile-time CPU clock metadata.

include!(concat!(env!("OUT_DIR"), "/cpu.rs"));

/// Returns the configured CPU clock in hertz.
#[inline]
#[must_use]
pub const fn cpu_hz() -> u32 {
    CPU_HZ
}

/// Returns the number of CPU cycles in one microsecond.
#[inline]
#[must_use]
pub const fn cycles_per_us() -> u32 {
    CPU_HZ / 1_000_000
}
