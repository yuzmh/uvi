//! Raw TWI register operations.
//!
//! The functions implement a blocking TWI master for 7-bit addresses. Pin
//! ownership, frequency selection, and error mapping live in `una-core`;
//! this layer accepts a precomputed `TWBR` value and prescaler code and
//! returns the raw TWI status codes.
//!
//! Every wait for a hardware status is bounded by a fixed iteration count, so
//! a stuck bus produces [`STATUS_TIMEOUT`] instead of hanging the program.

use crate::mcu;

/// `TWINT` bit of `TWCR`.
const TWINT: u8 = 0x80;

/// `TWEA` bit of `TWCR`.
const TWEA: u8 = 0x40;

/// `TWSTA` bit of `TWCR`.
const TWSTA: u8 = 0x20;

/// `TWSTO` bit of `TWCR`.
const TWSTO: u8 = 0x10;

/// `TWEN` bit of `TWCR`.
const TWEN: u8 = 0x04;

/// Offset of `TWSR` from `TWBR`.
const STATUS: u16 = 1;

/// Offset of `TWDR` from `TWBR`.
const DATA: u16 = 3;

/// Offset of `TWCR` from `TWBR`.
const CONTROL: u16 = 4;

/// Iterations to wait for `TWINT` before reporting a timeout.
const WAIT_LIMIT: u16 = 50_000;

/// Status: a START condition was transmitted.
pub const STATUS_START: u8 = 0x08;

/// Status: a repeated START condition was transmitted.
pub const STATUS_RESTART: u8 = 0x10;

/// Status: `SLA+W` was transmitted and acknowledged.
pub const STATUS_ADDRESS_WRITE_ACK: u8 = 0x18;

/// Status: `SLA+W` was transmitted and not acknowledged.
pub const STATUS_ADDRESS_WRITE_NACK: u8 = 0x20;

/// Status: a data byte was transmitted and acknowledged.
pub const STATUS_DATA_ACK: u8 = 0x28;

/// Status: a data byte was transmitted and not acknowledged.
pub const STATUS_DATA_NACK: u8 = 0x30;

/// Status: `SLA+R` was transmitted and acknowledged.
pub const STATUS_ADDRESS_READ_ACK: u8 = 0x40;

/// Status: `SLA+R` was transmitted and not acknowledged.
pub const STATUS_ADDRESS_READ_NACK: u8 = 0x48;

/// Status: a data byte was received and acknowledged.
pub const STATUS_READ_ACK: u8 = 0x50;

/// Status: a data byte was received and not acknowledged.
pub const STATUS_READ_NACK: u8 = 0x58;

/// Status returned when the hardware did not finish in time.
pub const STATUS_TIMEOUT: u8 = 0xFF;

/// Returns the board pins `(sda, scl)` for the selected MCU.
#[must_use]
pub const fn pins() -> (u8, u8) {
    match mcu::twi_pins() {
        Some(pins) => pins,
        None => (0, 0),
    }
}

/// Returns the register block base.
#[inline]
const fn regs() -> u16 {
    match mcu::twi() {
        Some(base) => base,
        None => 0,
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

/// Disables the peripheral, writes the `TWBR` value and prescaler, and
/// enables it again.
///
/// `prescaler` is the two-bit prescaler code (`0..=3`).
#[inline]
pub fn init(twbr: u8, prescaler: u8) {
    let base = regs();

    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(base + CONTROL, 0) };

    // SAFETY: `TWBR` accepts any byte, and the prescaler field is written
    // with the two low bits of the argument.
    unsafe { write(base, twbr) };

    // SAFETY: `base + STATUS` is the fixed `TWSR` register.
    unsafe { write(base + STATUS, prescaler & 0x03) };

    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(base + CONTROL, TWEN) };
}

/// Disables the peripheral.
#[inline]
pub fn disable() {
    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(regs() + CONTROL, 0) };
}

/// Sends a START condition and waits for the hardware.
#[inline]
#[must_use]
pub fn start(repeated: bool) -> u8 {
    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(regs() + CONTROL, TWEN | TWSTA | TWINT) };

    let expected = if repeated {
        STATUS_RESTART
    } else {
        STATUS_START
    };

    after(expected)
}

/// Sends a STOP condition without waiting.
#[inline]
pub fn stop() {
    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(regs() + CONTROL, TWEN | TWSTO | TWINT) };
}

/// Sends `SLA` plus the direction bit and waits for the acknowledgement.
#[inline]
#[must_use]
pub fn send_address(address: u8, reading: bool) -> u8 {
    let base = regs();
    let byte = (address << 1) | u8::from(reading);

    // SAFETY: `base + DATA` is the fixed `TWDR` register and accepts any byte.
    unsafe { write(base + DATA, byte) };

    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(base + CONTROL, TWEN | TWINT) };

    let expected = if reading {
        STATUS_ADDRESS_READ_ACK
    } else {
        STATUS_ADDRESS_WRITE_ACK
    };

    after(expected)
}

/// Sends one data byte and waits for the acknowledgement.
#[inline]
#[must_use]
pub fn send_byte(byte: u8) -> u8 {
    let base = regs();

    // SAFETY: `base + DATA` is the fixed `TWDR` register and accepts any byte.
    unsafe { write(base + DATA, byte) };

    // SAFETY: `base + CONTROL` is the fixed `TWCR` register.
    unsafe { write(base + CONTROL, TWEN | TWINT) };

    after(STATUS_DATA_ACK)
}

/// Receives one byte, acknowledging it when `ack` is set.
#[inline]
#[must_use]
pub fn receive_byte(ack: bool) -> u8 {
    let control = regs() + CONTROL;
    let value = TWEN | TWINT | if ack { TWEA } else { 0 };

    // SAFETY: `control` is the fixed `TWCR` register.
    unsafe { write(control, value) };

    let expected = if ack {
        STATUS_READ_ACK
    } else {
        STATUS_READ_NACK
    };

    after(expected)
}

/// Returns the last byte read from or written to `TWDR`.
#[inline]
#[must_use]
pub fn data() -> u8 {
    // SAFETY: `base + DATA` is the fixed `TWDR` register.
    unsafe { read(regs() + DATA) }
}

/// Waits for `TWINT` and returns the masked status.
#[inline]
fn wait() -> u8 {
    let base = regs();

    for _ in 0..WAIT_LIMIT {
        // SAFETY: `base + CONTROL` and `base + STATUS` are fixed registers.
        unsafe {
            if (read(base + CONTROL) & TWINT) != 0 {
                return read(base + STATUS) & 0xF8;
            }
        }
    }

    STATUS_TIMEOUT
}

/// Returns the observed status, preferring `expected` when it matches.
#[inline]
fn after(expected: u8) -> u8 {
    let status = wait();

    if status == expected { expected } else { status }
}
