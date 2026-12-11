//! CPU clock information.
//!
//! AVR clock sources are selected by fuses, not at run time. The frequency is
//! fixed at compile time through the `UNA_F_CPU` environment variable and
//! defaults to 16 MHz.

use una_core::Frequency;

include!(concat!(env!("OUT_DIR"), "/cpu.rs"));

/// The clock tree of the selected AVR.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clock;

impl Clock {
    /// Returns the CPU clock frequency.
    #[inline(always)]
    pub const fn cpu() -> Frequency {
        Frequency::from_hz(CPU_HZ)
    }

    /// Returns the peripheral bus clock frequency.
    ///
    /// AVR uses one synchronous clock for the CPU and peripherals.
    #[inline(always)]
    pub const fn bus() -> Frequency {
        Self::cpu()
    }

    /// Returns the number of CPU cycles in one microsecond.
    #[inline(always)]
    pub const fn cycles_per_us() -> u32 {
        CPU_HZ / 1_000_000
    }
}
