//! Raw sleep and power-reduction register operations.
//!
//! [`sleep`] stops the CPU and selected clocks until a wake source fires.
//! [`set_pr0`] and [`set_pr1`] gate the clock of unused peripherals to lower
//! the supply current while the CPU is awake.

use crate::irq;
use crate::pac::device::CPU;

/// Mask of the `SM` field in `SMCR`.
const SM_MASK: u8 = 0b0000_0111;

/// `SE` bit of `SMCR`.
const SE: u8 = 1 << 0;

/// Puts the MCU into `mode` until a wake source fires.
///
/// `mode` is the raw `SM` field value of `SMCR` and must be one of the values
/// the selected MCU implements. On the `ATmega328P` and `ATmega2560` these are 0
/// (idle), 1 (ADC noise reduction), 2 (power-down), 3 (power-save), 6
/// (standby), and 7 (extended standby).
///
/// The caller must enable the interrupt that should wake the MCU *and* global
/// interrupts before calling this function, otherwise the MCU stays asleep
/// until it is reset.
///
/// # Side effects
///
/// Sets the sleep-enable bit, executes the `sleep` instruction, and clears the
/// sleep-enable bit again after wake-up. The selected mode stays in `SMCR`.
pub fn sleep(mode: u8) {
    let cpu = cpu();

    // SAFETY: only the `SE` and `SM` fields of `SMCR` are written; the
    // remaining bits are reserved and stay clear.
    cpu.smcr()
        .write(|w| unsafe { w.bits(SE | ((mode & SM_MASK) << 1)) });

    avr_device::asm::sleep();

    cpu.smcr().modify(|_, w| w.se().clear_bit());
}

/// Sets or clears `mask` in the power reduction register (`PRR` on the
/// `ATmega328P`, `PRR0` on the `ATmega32U4` and `ATmega2560`).
///
/// `enabled = true` sets the bits, which **removes** the clock and power from
/// the matching peripherals. `mask` is a raw `PRR` bit mask; the peripheral to
/// bit mapping is documented in `una-core`.
///
/// # Side effects
///
/// Runs inside a critical section so the read-modify-write cannot race with an
/// interrupt that touches the same register.
pub fn set_pr0(mask: u8, enabled: bool) {
    irq::free(|| {
        #[cfg(feature = "atmega328p")]
        let register = cpu().prr();

        #[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
        let register = cpu().prr0();

        let next = apply(register.read().bits(), mask, enabled);

        // SAFETY: only the power-reduction bits in `mask` are modified; every
        // other bit is preserved from the value just read.
        register.write(|w| unsafe { w.bits(next) });
    });
}

/// Sets or clears `mask` in `PRR1` on the `ATmega32U4` and `ATmega2560`.
///
/// `enabled = true` sets the bits, which **removes** the clock and power from
/// the matching peripherals. `mask` is a raw `PRR1` bit mask. On the
/// `ATmega2560` it covers timer counters 3..5 and USARTs 1..3; on the
/// `ATmega32U4` it covers timer counters 3 and 4 and the USB controller. The
/// peripheral to bit mapping is documented in `una-core`.
///
/// # Side effects
///
/// Runs inside a critical section so the read-modify-write cannot race with an
/// interrupt that touches the same register.
#[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
pub fn set_pr1(mask: u8, enabled: bool) {
    irq::free(|| {
        let register = cpu().prr1();
        let next = apply(register.read().bits(), mask, enabled);

        // SAFETY: only the power-reduction bits in `mask` are modified; every
        // other bit is preserved from the value just read.
        register.write(|w| unsafe { w.bits(next) });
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

/// Returns the CPU register block.
const fn cpu() -> &'static crate::pac::device::cpu::RegisterBlock {
    // SAFETY: the CPU register block is a fixed memory-mapped peripheral. All
    // accesses go through the PAC's volatile register operations.
    unsafe { &*CPU::ptr() }
}
