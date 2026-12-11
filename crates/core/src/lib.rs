//! Hardware-independent primitives for the una embedded framework.
//!
//! This crate contains typed units, compact errors, and scheduling logic. It
//! never touches hardware and has no dependencies, so it can be tested on the
//! host as well as compiled for AVR.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod error;
mod schedule;
pub mod units;

pub use error::{Error, Result};
pub use schedule::Schedule;
pub use units::{
    Baud, Bytes, Current, Frequency, Percent, Power, Time, Units, Voltage,
};
