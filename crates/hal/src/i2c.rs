//! Raw TWI register operations.
//!
//! The functions implement a blocking TWI master for 7-bit addresses. Pin
//! ownership, frequency selection, and error mapping live in `una-core`;
//! this layer accepts a precomputed `TWBR` value and prescaler code and
//! returns the raw TWI status codes.
//!
//! Every wait for a hardware status is bounded by a fixed iteration count, so
//! a stuck bus produces [`STATUS_TIMEOUT`] instead of hanging the program.

use crate::pac::device;

/// The register block of the TWI peripheral.
type Regs = device::twi::RegisterBlock;

/// Returns the board pins `(sda, scl)` for the selected MCU.
#[cfg(feature = "atmega328p")]
#[must_use]
pub const fn pins() -> (u8, u8) {
    (18, 19)
}

/// Returns the board pins `(sda, scl)` for the selected MCU.
#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
#[must_use]
pub const fn pins() -> (u8, u8) {
    (20, 21)
}

/// Returns the board pins `(sda, scl)` for the selected MCU.
#[cfg(all(
    feature = "atmega32u4",
    not(feature = "atmega328p"),
    not(feature = "atmega2560")
))]
#[must_use]
pub const fn pins() -> (u8, u8) {
    (2, 3)
}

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

/// Returns the register block of the TWI peripheral.
#[inline]
const fn regs() -> &'static Regs {
    // SAFETY: the pointer comes from a PAC constant for a peripheral that
    // exists exactly once, so the block is a valid static hardware mapping.
    unsafe { &*device::TWI::ptr() }
}

/// Disables the peripheral, writes the `TWBR` value and prescaler, and
/// enables it again.
///
/// `prescaler` is the two-bit prescaler code (`0..=3`).
#[inline]
pub fn init(twbr: u8, prescaler: u8) {
    let regs = regs();

    regs.twcr().write(|w| w.twen().clear_bit());

    // SAFETY: `TWBR` is an 8-bit data register that accepts any value.
    regs.twbr().write(|w| unsafe { w.bits(twbr) });

    regs.twsr().write(|w| match prescaler {
        0 => w.twps().prescaler_1(),
        1 => w.twps().prescaler_4(),
        2 => w.twps().prescaler_16(),
        _ => w.twps().prescaler_64(),
    });

    regs.twcr().write(|w| w.twen().set_bit());
}

/// Disables the peripheral.
#[inline]
pub fn disable() {
    regs().twcr().write(|w| w.twen().clear_bit());
}

/// Sends a START condition and waits for the hardware.
///
/// `repeated` selects the expected status; the raw status is returned either
/// way so the caller can distinguish all bus conditions.
#[inline]
#[must_use]
pub fn start(repeated: bool) -> u8 {
    regs()
        .twcr()
        .write(|w| w.twen().set_bit().twsta().set_bit().twint().set_bit());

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
    regs()
        .twcr()
        .write(|w| w.twen().set_bit().twsto().set_bit().twint().set_bit());
}

/// Sends `SLA` plus the direction bit and waits for the acknowledgement.
///
/// The address is the 7-bit address without the read/write bit. Returns the
/// raw status, or [`STATUS_TIMEOUT`] when the hardware does not finish.
#[inline]
#[must_use]
pub fn send_address(address: u8, reading: bool) -> u8 {
    let byte = (address << 1) | u8::from(reading);

    // SAFETY: `TWDR` is a plain data register that accepts any byte value.
    regs().twdr().write(|w| unsafe { w.bits(byte) });
    regs()
        .twcr()
        .write(|w| w.twen().set_bit().twint().set_bit());

    let expected = if reading {
        STATUS_ADDRESS_READ_ACK
    } else {
        STATUS_ADDRESS_WRITE_ACK
    };

    after(expected)
}

/// Sends one data byte and waits for the acknowledgement.
///
/// Returns the raw status, or [`STATUS_TIMEOUT`] when the hardware does not
/// finish.
#[inline]
#[must_use]
pub fn send_byte(byte: u8) -> u8 {
    // SAFETY: `TWDR` is a plain data register that accepts any byte value.
    regs().twdr().write(|w| unsafe { w.bits(byte) });
    regs()
        .twcr()
        .write(|w| w.twen().set_bit().twint().set_bit());

    after(STATUS_DATA_ACK)
}

/// Receives one byte, acknowledging it when `ack` is set.
///
/// Returns the raw status, or [`STATUS_TIMEOUT`] when the hardware does not
/// finish. The received byte is read with [`data`].
#[inline]
#[must_use]
pub fn receive_byte(ack: bool) -> u8 {
    regs().twcr().write(|w| {
        let w = w.twen().set_bit().twint().set_bit();

        if ack {
            w.twea().set_bit()
        } else {
            w.twea().clear_bit()
        }
    });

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
    regs().twdr().read().bits()
}

/// Waits for `TWINT` and returns the masked status.
#[inline]
fn wait() -> u8 {
    for _ in 0..WAIT_LIMIT {
        if regs().twcr().read().twint().bit_is_set() {
            return regs().twsr().read().bits() & 0xF8;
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
