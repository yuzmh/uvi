//! Raw EEPROM register operations.
//!
//! The on-chip EEPROM keeps its contents across reset and power loss. A write
//! erases and programs one byte in a single internal cycle, so there is no
//! separate erase step.
//!
//! # Blocking behavior
//!
//! The controller stays busy for about 3.4 ms after a write. [`read`] and
//! [`write`] poll it with a bounded loop, so a stuck controller cannot hang the
//! caller forever. [`wait_ready`] reports whether the wait completed or hit the
//! bound; the high-level layer maps a timed-out wait to `Error::Timeout`.
//!
//! # Endurance
//!
//! Each byte is rated for 100,000 erase/write cycles.

use crate::irq;
use crate::pac::device::EEPROM;
use crate::pac::device::eeprom::RegisterBlock;

/// Number of addressable bytes on the `ATmega328P` and `ATmega32U4`.
#[cfg(any(feature = "atmega328p", feature = "atmega32u4"))]
const CAPACITY: u16 = 1024;

/// Number of addressable bytes on the `ATmega2560`.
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

/// Returns the number of addressable EEPROM bytes.
#[must_use]
pub const fn capacity() -> u16 {
    CAPACITY
}

/// Returns `true` when the EEPROM controller can start a new access.
#[must_use]
pub fn ready() -> bool {
    !registers().eecr().read().eepe().bit_is_set()
}

/// Polls the controller until it is ready.
///
/// Returns `false` when the bounded wait expires with a write still in
/// progress.
#[must_use]
pub fn wait_ready() -> bool {
    let mut remaining = WAIT_LIMIT;

    while !ready() {
        if remaining == 0 {
            return false;
        }

        remaining -= 1;
    }

    true
}

/// Reads one byte from `address`.
///
/// The call waits for any pending write with the same bound as [`wait_ready`]
/// and then starts the read. A caller that must detect a stuck controller
/// should call [`wait_ready`] first; a timed-out wait here still issues the
/// read and may return a stale byte.
///
/// The caller must keep `address` below [`capacity`]; the hardware aliases
/// out-of-range addresses onto the low address bits.
#[must_use]
pub fn read(address: u16) -> u8 {
    let _ = wait_ready();

    let block = registers();

    // Both supported PACs describe the address as a single 16-bit register, so
    // one write covers the low and high address bytes.
    block.eear().write(|w| w.set(address));
    block.eecr().write(|w| w.eere().set_bit());

    block.eedr().read().bits()
}

/// Writes `value` to `address` and waits for the erase/write cycle to finish.
///
/// The byte is erased and programmed in one cycle. The call blocks for about
/// 3.4 ms while the controller works. A caller that must detect a stuck
/// controller should call [`wait_ready`] before and after this function.
///
/// The caller must keep `address` below [`capacity`]; the hardware aliases
/// out-of-range addresses onto the low address bits.
pub fn write(address: u16, value: u8) {
    let _ = wait_ready();

    let block = registers();

    block.eear().write(|w| w.set(address));
    block.eedr().write(|w| w.set(value));

    irq::free(|| {
        // `EEMPE` arms the write for four CPU cycles. The following `EEPE`
        // write starts the erase-and-write cycle and must follow within that
        // window. A single assembly block keeps the two stores adjacent; the
        // compiler would otherwise be free to recompute the register value
        // between them.
        //
        // SAFETY: both stores target the fixed `EECR` data address and only
        // write the `EEMPE` and `EEPE` values, leaving the other control bits
        // clear. `r24`, `r30`, and `r31` are declared as clobbered, and
        // interrupts are disabled by `free`, so no handler runs between the
        // stores.
        let address = EEPROM::ptr() as usize;
        let [lo, hi] = address.to_le_bytes();
        unsafe {
            core::arch::asm!(
                "mov r30, {lo}",
                "mov r31, {hi}",
                "ldi r24, {eempe}",
                "st Z, r24",
                "ldi r24, {eepe}",
                "st Z, r24",
                lo = in(reg) lo,
                hi = in(reg) hi,
                eempe = const EEMPE,
                eepe = const EEPE,
                out("r24") _,
                out("r30") _,
                out("r31") _,
                options(nostack, preserves_flags)
            );
        }
    });

    let _ = wait_ready();
}

/// Returns the EEPROM register block.
const fn registers() -> &'static RegisterBlock {
    // SAFETY: the EEPROM register block is a fixed memory-mapped peripheral.
    // All accesses go through the PAC's volatile register operations.
    unsafe { &*EEPROM::ptr() }
}
