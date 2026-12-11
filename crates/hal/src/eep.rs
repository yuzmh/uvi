//! Non-volatile EEPROM access.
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

use crate::interrupts;
use crate::pac::device::EEPROM;
use crate::pac::device::eeprom::RegisterBlock;
use una_core::{Error, Result};

/// Number of addressable bytes on the ATmega328P.
#[cfg(feature = "atmega328p")]
const CAPACITY: u16 = 1024;

/// Number of addressable bytes on the ATmega2560.
#[cfg(feature = "atmega2560")]
const CAPACITY: u16 = 4096;

/// Number of consecutive busy polls before a wait is reported as timed out.
///
/// A normal write completes in a few thousand cycles, so this bound is only
/// reached when the controller is stuck.
const WAIT_LIMIT: u32 = 1_000_000;

/// `EEMPE` bit of `EECR`.
const EEMPE: u8 = 1 << 2;

/// `EEPE` bit of `EECR`.
const EEPE: u8 = 1 << 1;

/// Blocking access to the on-chip EEPROM.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eeprom;

impl Eeprom {
    /// Creates an EEPROM accessor.
    ///
    /// This performs no hardware access and leaves a pending write untouched.
    #[inline(always)]
    pub const fn new() -> Self {
        Self
    }

    /// Returns the number of addressable EEPROM bytes.
    ///
    /// The value is 1024 for the ATmega328P and 4096 for the ATmega2560.
    #[inline(always)]
    pub const fn len(&self) -> u16 {
        CAPACITY
    }

    /// Returns `false`; the EEPROM always has a non-zero capacity.
    #[inline(always)]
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

        let block = registers();
        Self::wait_ready(block)?;

        // Both supported PACs describe the address as a single 16-bit register,
        // so one write covers the low and high address bytes.
        block.eear().write(|w| w.set(address));
        block.eecr().write(|w| w.eere().set_bit());

        Ok(block.eedr().read().bits())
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

        let block = registers();
        Self::wait_ready(block)?;

        block.eear().write(|w| w.set(address));
        block.eedr().write(|w| w.set(value));

        interrupts::free(|| {
            // EEMPE arms the write for four CPU cycles. The following EEPE
            // write starts the erase-and-write cycle and must follow within
            // that window. A single assembly block keeps the two stores
            // adjacent; the compiler would otherwise be free to recompute the
            // register value between them.
            //
            // SAFETY: both stores target the fixed `EECR` data address and only
            // write the `EEMPE` and `EEPE` values, leaving the other control
            // bits clear. `Z` and `r24` are declared as clobbered, and
            // interrupts are disabled by `free`, so no handler runs between the
            // stores.
            let address = EEPROM::ptr() as usize as u16;
            unsafe {
                core::arch::asm!(
                    "mov r30, {lo}",
                    "mov r31, {hi}",
                    "ldi r24, {eempe}",
                    "st Z, r24",
                    "ldi r24, {eepe}",
                    "st Z, r24",
                    lo = in(reg) (address & 0xff) as u8,
                    hi = in(reg) (address >> 8) as u8,
                    eempe = const EEMPE,
                    eepe = const EEPE,
                    out("r24") _,
                    out("r30") _,
                    out("r31") _,
                    options(nostack, preserves_flags)
                );
            }
        });

        Self::wait_ready(block)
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

    /// Polls the controller until the previous write has completed.
    fn wait_ready(block: &RegisterBlock) -> Result<()> {
        let mut remaining = WAIT_LIMIT;

        while block.eecr().read().eepe().bit_is_set() {
            if remaining == 0 {
                return Err(Error::Timeout);
            }

            remaining -= 1;
        }

        Ok(())
    }
}

/// Returns the EEPROM register block.
fn registers() -> &'static RegisterBlock {
    // SAFETY: the EEPROM register block is a fixed memory-mapped peripheral.
    // All accesses go through the PAC's volatile register operations.
    unsafe { &*EEPROM::ptr() }
}
