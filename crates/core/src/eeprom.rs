//! High-level EEPROM driver.
//!
//! The EEPROM keeps its contents across reset and power loss. Writes erase the
//! target byte and program the new value in one internal cycle, so there is no
//! separate erase step to perform first.
//!
//! # Blocking behavior
//!
//! [`Eeprom::write`] and [`Eeprom::update`] poll the EEPROM controller until
//! the internal erase-and-write cycle is complete, which takes about 3.4 ms at
//! the rated supply voltage. The CPU keeps executing code during the cycle, but
//! the driver does not return to the caller and does not start a second access
//! until the controller is ready. [`Eeprom::read`] waits for a pending write in
//! the same way before starting the read. Use [`Eeprom::update`] to avoid
//! rewriting bytes that already hold the requested value.
//!
//! # Endurance
//!
//! Each byte is rated for 100,000 erase/write cycles. Writing in tight loops
//! wears out the memory quickly, so prefer [`Eeprom::update`] for configuration
//! values that usually do not change.

use uvi_hal::eeprom as hw;

use crate::{Error, Result};

/// Number of addressable EEPROM bytes on the selected MCU.
const CAPACITY: u16 = hw::capacity();

/// Blocking access to the on-chip EEPROM.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eeprom;

impl Eeprom {
    /// Creates an EEPROM accessor.
    ///
    /// This performs no hardware access and leaves a pending write untouched.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns the number of addressable EEPROM bytes.
    ///
    /// The value is 1024 for the `ATmega328P` and 4096 for the `ATmega2560`.
    #[must_use]
    pub const fn len(&self) -> u16 {
        CAPACITY
    }

    /// Returns `false`; the EEPROM always has a non-zero capacity.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        CAPACITY == 0
    }

    /// Reads one byte from `address`.
    ///
    /// The call waits for any pending write before starting the read and is
    /// therefore blocking while the controller is busy.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when `address` is at or above
    /// [`Eeprom::len`]. Returns [`Error::Timeout`] when a pending write does
    /// not finish.
    pub fn read(&mut self, address: u16) -> Result<u8> {
        if address >= CAPACITY {
            return Err(Error::OutOfRange);
        }

        if !hw::wait_ready() {
            return Err(Error::Timeout);
        }

        Ok(hw::read(address))
    }

    /// Writes one byte to `address`.
    ///
    /// The byte is erased and programmed in one cycle. The call blocks until
    /// the controller reports completion, so it takes about 3.4 ms.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when `address` is at or above
    /// [`Eeprom::len`]. Returns [`Error::Timeout`] when a pending write does not
    /// finish.
    pub fn write(&mut self, address: u16, value: u8) -> Result<()> {
        if address >= CAPACITY {
            return Err(Error::OutOfRange);
        }

        if !hw::wait_ready() {
            return Err(Error::Timeout);
        }

        hw::write(address, value);

        if hw::wait_ready() {
            Ok(())
        } else {
            Err(Error::Timeout)
        }
    }

    /// Writes `value` only when the stored byte differs.
    ///
    /// This is the preferred way to persist a value that changes rarely: it
    /// reads first and skips the erase/write cycle when the byte already
    /// matches, which saves endurance and blocks for a much shorter time.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when `address` is at or above
    /// [`Eeprom::len`]. Returns [`Error::Timeout`] when a pending write does not
    /// finish.
    pub fn update(&mut self, address: u16, value: u8) -> Result<()> {
        if self.read(address)? == value {
            Ok(())
        } else {
            self.write(address, value)
        }
    }
}
