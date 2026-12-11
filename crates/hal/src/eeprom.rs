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
use crate::mcu::{self, Eeprom};

/// Number of consecutive busy polls before a wait is reported as timed out.
///
/// A normal write completes in a few thousand cycles, so this bound is only
/// reached when the controller is stuck.
const WAIT_LIMIT: u32 = 1_000_000;

/// `EEMPE` bit of `EECR`.
const EEMPE: u8 = 1 << 2;

/// `EEPE` bit of `EECR`.
const EEPE: u8 = 1 << 1;

/// `EERE` bit of `EECR`.
const EERE: u8 = 1 << 0;

/// Returns the EEPROM addresses.
#[inline]
const fn regs() -> Eeprom {
    match mcu::eeprom() {
        Some(eeprom) => eeprom,
        None => Eeprom {
            eecr: 0,
            eedr: 0,
            eear: 0,
            capacity: 0,
        },
    }
}

/// Reads a volatile byte register.
#[inline]
unsafe fn read_byte(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
#[inline]
unsafe fn write_byte(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Returns the number of addressable EEPROM bytes.
#[must_use]
pub const fn capacity() -> u16 {
    regs().capacity
}

/// Returns `true` when the EEPROM controller can start a new access.
#[must_use]
pub fn ready() -> bool {
    let eeprom = regs();

    // SAFETY: `eecr` is the fixed control register.
    (unsafe { read_byte(eeprom.eecr) } & EEPE) == 0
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
/// The caller must keep `address` below [`capacity`]; the hardware aliases
/// out-of-range addresses onto the low address bits.
#[must_use]
pub fn read(address: u16) -> u8 {
    let _ = wait_ready();

    let eeprom = regs();

    // SAFETY: the address and data registers belong to the fixed EEPROM
    // block; `address` is handled as a 16-bit address.
    unsafe {
        core::ptr::write_volatile(eeprom.eear as *mut u16, address);
        write_byte(eeprom.eecr, EERE);
        read_byte(eeprom.eedr)
    }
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

    let eeprom = regs();

    // SAFETY: the address and data registers belong to the fixed EEPROM
    // block. `address` is handled as a 16-bit address.
    unsafe {
        core::ptr::write_volatile(eeprom.eear as *mut u16, address);
        write_byte(eeprom.eedr, value);
    }

    irq::free(|| {
        // `EEMPE` arms the write for four CPU cycles. The following `EEPE`
        // write starts the erase-and-write cycle and must follow within that
        // window. A single assembly block keeps the two stores adjacent; the
        // compiler would otherwise be free to recompute the register value
        // between them.
        //
        // SAFETY: both stores target the fixed `EECR` address and only write
        // the `EEMPE` and `EEPE` values, leaving the other control bits clear.
        // `r24`, `r30`, and `r31` are declared as clobbered, and interrupts are
        // disabled by `free`, so no handler runs between the stores.
        let [lo, hi] = eeprom.eecr.to_le_bytes();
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
