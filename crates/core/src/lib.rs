//! High-level, zero-cost API for the una embedded framework.
//!
//! Pure types (units, errors, scheduling) are always available and can be
//! tested on the host. Hardware-facing modules are compiled only for a
//! supported architecture and the selected feature set; they wrap the
//! low-level register layer in `una-hal`.

#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

mod elec;
mod err;
mod sched;
mod unit;
pub mod units;

pub use err::{Error, Result};
pub use sched::Schedule;
pub use units::{Baud, Bytes, Current, Frequency, Percent, Power, Time, Units, Voltage};

#[cfg(all(feature = "clk", target_arch = "avr"))]
pub mod clock;

#[cfg(all(feature = "pin", target_arch = "avr"))]
pub mod pin;

#[cfg(all(feature = "dly", target_arch = "avr"))]
pub mod delay;

#[cfg(all(feature = "time", target_arch = "avr"))]
pub mod time;
