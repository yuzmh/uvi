//! High-level I2C driver.
//!
//! [`I2c`] implements a blocking TWI master for 7-bit addresses. External
//! pull-up resistors on SDA and SCL are required; the internal pull-ups of
//! the AVR are too weak for a reliable bus and are not enabled.
//!
//! The divider is computed and validated in this layer, while register access
//! and bounded waits live in the low-level HAL. Every wait for a hardware
//! status is bounded, so a stuck bus produces [`Error::Timeout`] instead of
//! hanging the program.

use una_hal::i2c as hal;

use crate::gpio::{Mode, Pin};
use crate::{Error, Frequency, Result};

/// `(sda, scl)` Arduino pin numbers of the TWI peripheral.
#[cfg(feature = "atmega328p")]
const PIN_NUMBERS: (u8, u8) = (18, 19);

/// `(sda, scl)` Arduino pin numbers of the TWI peripheral.
#[cfg(feature = "atmega32u4")]
const PIN_NUMBERS: (u8, u8) = (2, 3);

/// `(sda, scl)` Arduino pin numbers of the TWI peripheral.
#[cfg(all(feature = "atmega2560", not(feature = "atmega328p")))]
const PIN_NUMBERS: (u8, u8) = (20, 21);

/// Prescaler codes and their divisors.
const PRESCALERS: [(u8, u32); 4] = [(0, 1), (1, 4), (2, 16), (3, 64)];

/// The fastest supported SCL frequency.
const MAX_SCL: u32 = 400_000;

/// Returns the configured CPU clock in hertz.
#[cfg(feature = "clock")]
#[inline]
const fn cpu_hz() -> u32 {
    crate::clock::Clock::cpu().as_hz()
}

/// Returns the configured CPU clock in hertz.
#[cfg(not(feature = "clock"))]
#[inline]
const fn cpu_hz() -> u32 {
    una_hal::clock::CPU_HZ
}

/// Validates a 7-bit slave address.
const fn check_address(address: u8) -> Result<u8> {
    if address > 0x7F {
        return Err(Error::InvalidAddress);
    }

    Ok(address)
}

/// Computes `TWBR`, the prescaler code, and the actual SCL frequency.
///
/// The prescaler is the smallest of 1, 4, 16 and 64 that keeps `TWBR` inside
/// its 8-bit range.
fn settings(freq: Frequency) -> Result<(u8, u8, Frequency)> {
    let target = freq.as_hz();

    if target == 0 || target > MAX_SCL {
        return Err(Error::InvalidFrequency);
    }

    let base = cpu_hz()
        .checked_div(target)
        .ok_or(Error::InvalidFrequency)?;
    let offset = base.checked_sub(16).ok_or(Error::InvalidFrequency)?;

    for &(code, prescaler) in &PRESCALERS {
        let twbr = offset / (2 * prescaler);

        if twbr <= 255 {
            let actual = cpu_hz() / (16 + 2 * twbr * prescaler);

            let twbr_byte = u8::try_from(twbr).map_err(|_| Error::InvalidFrequency)?;

            return Ok((twbr_byte, code, Frequency::from_hz(actual)));
        }
    }

    Err(Error::InvalidFrequency)
}

/// Maps an unexpected TWI status to an error.
const fn status_error(status: u8) -> Error {
    match status {
        hal::STATUS_TIMEOUT => Error::Timeout,
        hal::STATUS_ADDRESS_WRITE_NACK
        | hal::STATUS_DATA_NACK
        | hal::STATUS_ADDRESS_READ_NACK
        | hal::STATUS_READ_NACK => Error::Nack,
        _ => Error::Busy,
    }
}

/// Returns an error unless `status` equals `expected`.
const fn check_status(status: u8, expected: u8) -> Result<()> {
    if status == expected {
        Ok(())
    } else {
        Err(status_error(status))
    }
}

/// A blocking TWI master.
pub struct I2c {
    _pins: (Pin, Pin),
    freq: Frequency,
}

impl I2c {
    /// Creates a TWI master.
    ///
    /// `pins` is `(sda, scl)` and must be `(18, 19)` on the `ATmega328P`,
    /// `(2, 3)` on the `ATmega32U4`, or `(20, 21)` on the `ATmega2560`. Both
    /// pins are configured as inputs; the
    /// bus relies on external pull-up resistors and the peripheral drives the
    /// lines low itself.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unknown id or mismatched
    /// pins, [`Error::InvalidFrequency`] when the frequency is zero, above
    /// `400 kHz`, or cannot be reached, and any error reported while
    /// configuring a pin.
    pub fn new(id: u8, mut pins: (Pin, Pin), freq: Frequency) -> Result<Self> {
        if id != 0 {
            return Err(Error::InvalidArgument);
        }

        let (sda, scl) = PIN_NUMBERS;

        if pins.0.number() != sda || pins.1.number() != scl {
            return Err(Error::InvalidArgument);
        }

        let (twbr, prescaler, actual) = settings(freq)?;

        pins.0.mode(Mode::Input)?;
        pins.1.mode(Mode::Input)?;

        hal::init(twbr, prescaler);

        Ok(Self {
            _pins: pins,
            freq: actual,
        })
    }

    /// Changes the SCL frequency.
    ///
    /// The peripheral is disabled while the divider registers are updated and
    /// re-enabled afterwards. Do not call this while a transfer is in
    /// progress.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFrequency`] when the frequency is zero, above
    /// `400 kHz`, or cannot be reached. The previous frequency stays active
    /// in that case.
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let (twbr, prescaler, actual) = settings(freq)?;

        hal::init(twbr, prescaler);
        self.freq = actual;

        Ok(())
    }

    /// Returns the actual SCL frequency.
    ///
    /// The actual clock can differ slightly from the requested value because
    /// `TWBR` is truncated.
    #[must_use]
    pub const fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Writes `bytes` to a slave and sends a STOP condition.
    ///
    /// The address is a 7-bit address without the read/write bit. Sending an
    /// empty slice performs an address-only write, which is useful to probe
    /// for a device. A STOP condition is sent even when the transfer fails,
    /// so a NACK does not leave the bus busy.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidAddress`] for an address above `0x7F`,
    /// [`Error::Nack`] when the slave rejects the address or a byte,
    /// [`Error::Busy`] for a bus or arbitration error, and [`Error::Timeout`]
    /// when the hardware does not finish in time.
    pub fn write(&mut self, address: u8, bytes: &[u8]) -> Result<()> {
        let address = check_address(address)?;
        let result = write_inner(address, bytes);

        hal::stop();

        result
    }

    /// Reads `buffer.len()` bytes from a slave and sends a STOP condition.
    ///
    /// All bytes except the last are acknowledged, so a slave keeps sending
    /// until the buffer is full. The address is a 7-bit address without the
    /// read/write bit.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidAddress`] for an address above `0x7F`,
    /// [`Error::Nack`] when the slave rejects the address or a byte,
    /// [`Error::Busy`] for a bus or arbitration error, and [`Error::Timeout`]
    /// when the hardware does not finish in time.
    pub fn read(&mut self, address: u8, buffer: &mut [u8]) -> Result<()> {
        let address = check_address(address)?;
        let result = read_inner(address, buffer);

        hal::stop();

        result
    }

    /// Performs a write followed by a repeated START and a read.
    ///
    /// This is the usual way to read a register: the write phase selects the
    /// register, the repeated START keeps the bus owned by the master, and
    /// the read phase fetches the data. A single STOP terminates the combined
    /// transfer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidAddress`] for an address above `0x7F`,
    /// [`Error::Nack`] when the slave rejects the address or a byte,
    /// [`Error::Busy`] for a bus or arbitration error, and [`Error::Timeout`]
    /// when the hardware does not finish in time.
    pub fn write_read(&mut self, address: u8, write: &[u8], read: &mut [u8]) -> Result<()> {
        let address = check_address(address)?;
        let result = write_read_inner(address, write, read);

        hal::stop();

        result
    }
}

/// Write phase without the trailing STOP.
fn write_inner(address: u8, bytes: &[u8]) -> Result<()> {
    check_status(hal::start(false), hal::STATUS_START)?;
    check_status(
        hal::send_address(address, false),
        hal::STATUS_ADDRESS_WRITE_ACK,
    )?;

    for &byte in bytes {
        check_status(hal::send_byte(byte), hal::STATUS_DATA_ACK)?;
    }

    Ok(())
}

/// Read phase without the trailing STOP.
fn read_inner(address: u8, buffer: &mut [u8]) -> Result<()> {
    check_status(hal::start(false), hal::STATUS_START)?;
    check_status(
        hal::send_address(address, true),
        hal::STATUS_ADDRESS_READ_ACK,
    )?;

    receive(buffer)
}

/// Combined write/read phase without the trailing STOP.
fn write_read_inner(address: u8, write: &[u8], read: &mut [u8]) -> Result<()> {
    check_status(hal::start(false), hal::STATUS_START)?;
    check_status(
        hal::send_address(address, false),
        hal::STATUS_ADDRESS_WRITE_ACK,
    )?;

    for &byte in write {
        check_status(hal::send_byte(byte), hal::STATUS_DATA_ACK)?;
    }

    check_status(hal::start(true), hal::STATUS_RESTART)?;
    check_status(
        hal::send_address(address, true),
        hal::STATUS_ADDRESS_READ_ACK,
    )?;

    receive(read)
}

/// Receives a full buffer, acknowledging all but the last byte.
fn receive(buffer: &mut [u8]) -> Result<()> {
    let last = buffer.len().saturating_sub(1);

    for (index, slot) in buffer.iter_mut().enumerate() {
        let ack = index < last;
        let expected = if ack {
            hal::STATUS_READ_ACK
        } else {
            hal::STATUS_READ_NACK
        };

        check_status(hal::receive_byte(ack), expected)?;
        *slot = hal::data();
    }

    Ok(())
}

impl Drop for I2c {
    fn drop(&mut self) {
        hal::disable();
    }
}
