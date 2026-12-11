//! Raw SPI register operations.
//!
//! The functions drive the single SPI peripheral of the selected MCU as an
//! MSB-first master. Pin ownership and clock selection live in `una-core`;
//! this layer only accepts the already chosen prescaler and mode bits.
//!
//! All transfers are blocking: a byte is shifted out completely before the
//! function returns.

use crate::pac::device;

/// The register block of the SPI peripheral.
type Regs = device::spi::RegisterBlock;

/// Returns the register block of the SPI peripheral.
#[inline]
const fn regs() -> &'static Regs {
    // SAFETY: the pointer comes from a PAC constant for a peripheral that
    // exists exactly once, so the block is a valid static hardware mapping.
    unsafe { &*device::SPI::ptr() }
}

/// Enables the peripheral in master mode and applies the clock select bits.
///
/// `spr` is the two-bit prescaler code (`0..=3`) and `double` selects the
/// doubled-speed mode. The frame format is fixed to MSB first, mode 0.
#[inline]
pub fn init(spr: u8, double: bool) {
    let regs = regs();

    regs.spcr().write(|w| {
        w.spie()
            .clear_bit()
            .spe()
            .set_bit()
            .dord()
            .clear_bit()
            .mstr()
            .set_bit()
            .cpol()
            .bit(false)
            .cpha()
            .bit(false)
    });

    apply_clock(spr, double);
}

/// Applies new clock select bits without touching the rest of `SPCR`.
///
/// `spr` is the two-bit prescaler code (`0..=3`) and `double` selects the
/// doubled-speed mode.
#[inline]
pub fn set_clock(spr: u8, double: bool) {
    apply_clock(spr, double);
}

/// Applies the clock polarity and phase.
#[inline]
pub fn set_mode(cpol: bool, cpha: bool) {
    let regs = regs();

    regs.spcr()
        .modify(|_, w| w.cpol().bit(cpol).cpha().bit(cpha));
}

/// Disables the peripheral.
#[inline]
pub fn disable() {
    regs().spcr().write(|w| w.spe().clear_bit());
}

/// Exchanges one byte with the slave and returns the received byte.
///
/// Blocks until the shift register is empty. The chip-select line must be
/// asserted by the caller.
#[inline]
#[must_use]
pub fn transfer(byte: u8) -> u8 {
    let regs = regs();

    // SAFETY: `SPDR` is a plain data register that accepts any byte value.
    regs.spdr().write(|w| unsafe { w.bits(byte) });

    while regs.spsr().read().spif().bit_is_clear() {}

    regs.spdr().read().bits()
}

/// Writes the clock select bits to `SPCR` and `SPSR`.
#[inline]
fn apply_clock(spr: u8, double: bool) {
    let regs = regs();

    regs.spcr().modify(|_, w| match spr {
        0 => w.spr().fosc_4_2(),
        1 => w.spr().fosc_16_8(),
        2 => w.spr().fosc_64_32(),
        _ => w.spr().fosc_128_64(),
    });

    regs.spsr().write(|w| w.spi2x().bit(double));
}
