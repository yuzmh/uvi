//! Raw SPI register operations.
//!
//! The functions drive the single SPI peripheral of the selected MCU as an
//! MSB-first master. Pin ownership and clock selection live in `una-core`;
//! this layer only accepts the already chosen prescaler and mode bits.
//!
//! All transfers are blocking: a byte is shifted out completely before the
//! function returns.

use crate::mcu;

/// `SPE` bit of `SPCR`.
const SPE: u8 = 0x40;

/// `MSTR` bit of `SPCR`.
const MSTR: u8 = 0x10;

/// `CPOL`, `CPHA` bits of `SPCR`.
const CPOL: u8 = 0x08;
const CPHA: u8 = 0x04;

/// `SPR1`, `SPR0` bits of `SPCR`.
const SPR: u8 = 0x03;

/// `SPI2X` bit of `SPSR`.
const SPI2X: u8 = 0x01;

/// `SPIF` bit of `SPSR`.
const SPIF: u8 = 0x80;

/// Offset of `SPSR` from `SPCR`.
const STATUS: u16 = 1;

/// Offset of `SPDR` from `SPCR`.
const DATA: u16 = 2;

/// Returns the register block base.
#[inline]
const fn regs() -> u16 {
    match mcu::spi() {
        Some(base) => base,
        None => 0,
    }
}

/// Returns the board pins `(sck, miso, mosi, cs)` for the selected MCU.
#[must_use]
pub const fn pins() -> (u8, u8, u8, u8) {
    match mcu::spi_pins() {
        Some(pins) => pins,
        None => (0, 0, 0, 0),
    }
}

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

/// Applies `f` to a volatile byte register.
#[inline]
fn update(address: u16, f: impl FnOnce(u8) -> u8) {
    // SAFETY: the register belongs to the fixed SPI block.
    unsafe { write(address, f(read(address))) };
}

/// Enables the peripheral in master mode and applies the clock select bits.
///
/// `spr` is the two-bit prescaler code (`0..=3`) and `double` selects the
/// doubled-speed mode. The frame format is fixed to MSB first, mode 0.
#[inline]
pub fn init(spr: u8, double: bool) {
    let base = regs();

    // SAFETY: `base` is the fixed `SPCR` address. Interrupts and `DORD` stay
    // clear, and master mode with mode 0 is selected.
    unsafe { write(base, SPE | MSTR) };

    apply_clock(spr, double);
}

/// Applies new clock select bits without touching the rest of `SPCR`.
#[inline]
pub fn set_clock(spr: u8, double: bool) {
    apply_clock(spr, double);
}

/// Applies the clock polarity and phase.
#[inline]
pub fn set_mode(cpol: bool, cpha: bool) {
    let mask = CPOL | CPHA;
    let value = (u8::from(cpol) * CPOL) | (u8::from(cpha) * CPHA);

    update(regs(), |bits| (bits & !mask) | value);
}

/// Disables the peripheral.
#[inline]
pub fn disable() {
    update(regs(), |bits| bits & !SPE);
}

/// Exchanges one byte with the slave and returns the received byte.
///
/// Blocks until the shift register is empty. The chip-select line must be
/// asserted by the caller.
#[inline]
#[must_use]
pub fn transfer(byte: u8) -> u8 {
    let base = regs();

    // SAFETY: `base + DATA` is the fixed data register and accepts any byte.
    unsafe { write(base + DATA, byte) };

    // SAFETY: `base + STATUS` is the fixed status register.
    while (unsafe { read(base + STATUS) } & SPIF) == 0 {}

    // SAFETY: reading the data register returns the received byte.
    unsafe { read(base + DATA) }
}

/// Writes the clock select bits to `SPCR` and `SPSR`.
#[inline]
fn apply_clock(spr: u8, double: bool) {
    let base = regs();

    update(base, |bits| (bits & !SPR) | (spr & SPR));

    // SAFETY: `base + STATUS` is the fixed status register; every other bit
    // is left at its reset value.
    unsafe { write(base + STATUS, u8::from(double) * SPI2X) };
}
