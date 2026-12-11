//! Raw sleep and power-reduction register operations.
//!
//! [`sleep`] stops the CPU and selected clocks until a wake source fires.
//! [`set_pr`] gates the clock of unused peripherals to lower the supply
//! current while the CPU is awake.

use crate::irq;
use crate::mcu;

/// Reads a volatile byte register.
#[inline]
unsafe fn read(address: u16) -> u8 {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::read_volatile(address as *const u8) }
}

/// Writes a volatile byte register.
#[inline]
unsafe fn write(address: u16, value: u8) {
    // SAFETY: guaranteed by the caller.
    unsafe { core::ptr::write_volatile(address as *mut u8, value) }
}

/// Puts the MCU into `mode` until a wake source fires.
///
/// `mode` is the raw sleep-mode value of the selected device. Classic AVRs
/// use `SMCR` mode values 0 (idle), 1 (ADC noise reduction), 2 (power-down),
/// 3 (power-save), 6 (standby) and 7 (extended standby); reduced-core `ATtiny` parts
/// use `MCUCR` with values 0, 1 and 2.
///
/// The caller must enable the interrupt that should wake the MCU *and* global
/// interrupts before calling this function, otherwise the MCU stays asleep
/// until it is reset.
///
/// # Side effects
///
/// Sets the sleep-enable bit, executes the `sleep` instruction, and clears the
/// sleep-enable bit again after wake-up.
pub fn sleep(mode: u8) {
    let layout = mcu::sleep();
    let mode_bits = (mode & 0x07) << layout.shift;

    // SAFETY: only the sleep-enable and sleep-mode fields are written.
    unsafe { write(layout.reg, layout.se | mode_bits) };

    avr_device::asm::sleep();

    // SAFETY: only the sleep-enable bit is cleared.
    unsafe {
        let value = read(layout.reg);
        write(layout.reg, value & !layout.se);
    }
}

/// Sets or clears `mask` in the power reduction register selected by `index`.
///
/// `index` is 0 for `PRR`/`PRR0` and 1 for `PRR1`. `enabled = true` sets the
/// bits, which **removes** the clock and power from the matching peripherals.
///
/// # Side effects
///
/// Runs inside a critical section so the read-modify-write cannot race with an
/// interrupt that touches the same register.
pub fn set_pr(index: u8, mask: u8, enabled: bool) {
    if mask == 0 {
        return;
    }

    let registers = mcu::power();
    let address = match index {
        0 => registers.prr0,
        _ => registers.prr1,
    };

    if address == 0 {
        return;
    }

    irq::free(|| {
        // SAFETY: `address` is a fixed power-reduction register.
        let current = unsafe { read(address) };
        let next = apply(current, mask, enabled);

        // SAFETY: only the bits in `mask` are modified; every other bit is
        // preserved from the value just read.
        unsafe { write(address, next) };
    });
}

/// Sets or clears `mask` in a power reduction register value.
#[inline]
const fn apply(current: u8, mask: u8, enabled: bool) -> u8 {
    if enabled {
        current | mask
    } else {
        current & !mask
    }
}
