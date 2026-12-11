//! High-level CPU clock information.

use crate::Frequency;

/// The clock tree of the selected device.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clock;

impl Clock {
    /// Returns the CPU clock frequency.
    #[inline(always)]
    pub const fn cpu() -> Frequency {
        Frequency::from_hz(una_hal::clock::CPU_HZ)
    }

    /// Returns the peripheral bus frequency.
    #[inline(always)]
    pub const fn bus() -> Frequency {
        Self::cpu()
    }

    /// Returns the number of CPU cycles in one microsecond.
    #[inline(always)]
    pub const fn cycles_per_us() -> u32 {
        una_hal::clock::cycles_per_us()
    }
}
