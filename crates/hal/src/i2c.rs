//! Inter-integrated circuit bus.
//!
//! The driver implements a blocking TWI master for 7-bit addresses. External
//! pull-up resistors on SDA and SCL are required; the internal pull-ups of the
//! AVR are too weak for a reliable bus and are not enabled.
//!
//! Every wait for a hardware status is bounded by a fixed iteration count, so
//! a stuck bus produces [`Error::Timeout`] instead of hanging the program.

use una_core::{Error, Frequency, Result};

use crate::clock::CPU_HZ;
use crate::gpio::{Mode, Pin};
use crate::pac::device;

/// The register block of the TWI peripheral.
type Regs = device::twi::RegisterBlock;

const WAIT_LIMIT: u16 = 50_000;

// Complete TWI status codes, see the ATmega datasheet.
const STATUS_START: u8 = 0x08;
const STATUS_RESTART: u8 = 0x10;
const STATUS_SLAVE_WRITE_ACK: u8 = 0x18;
const STATUS_DATA_ACK: u8 = 0x28;
const STATUS_SLAVE_READ_ACK: u8 = 0x40;
const STATUS_READ_ACK: u8 = 0x50;
const STATUS_READ_NACK: u8 = 0x58;

/// `(sda, scl)` Arduino pin numbers of the TWI peripheral.
#[cfg(feature = "atmega328p")]
const PIN_NUMBERS: (u8, u8) = (18, 19);

/// `(sda, scl)` Arduino pin numbers of the TWI peripheral.
#[cfg(feature = "atmega2560")]
const PIN_NUMBERS: (u8, u8) = (20, 21);

fn check_address(address: u8) -> Result<u8> {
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
    const PRESCALERS: [(u8, u32); 4] = [(0, 1), (1, 4), (2, 16), (3, 64)];
    const MAX_SCL: u32 = 400_000;

    let target = freq.as_hz();

    if target == 0 || target > MAX_SCL {
        return Err(Error::InvalidFrequency);
    }

    let base = CPU_HZ.checked_div(target).ok_or(Error::InvalidFrequency)?;
    let offset = base.checked_sub(16).ok_or(Error::InvalidFrequency)?;

    for &(code, prescaler) in PRESCALERS.iter() {
        let twbr = offset / (2 * prescaler);

        if twbr <= 255 {
            let actual = CPU_HZ / (16 + 2 * twbr * prescaler);

            return Ok((twbr as u8, code, Frequency::from_hz(actual)));
        }
    }

    Err(Error::InvalidFrequency)
}

/// Maps an unexpected TWI status to an error.
fn status_error(status: u8) -> Error {
    match status {
        // Address or data was not acknowledged by the slave.
        0x20 | 0x30 | 0x48 | 0x58 => Error::Nack,
        // Bus error, arbitration lost or an impossible status code.
        _ => Error::Busy,
    }
}

/// A blocking TWI master.
pub struct I2c {
    regs: *const Regs,
    _pins: (Pin, Pin),
    freq: Frequency,
}

impl I2c {
    /// Creates a TWI master.
    ///
    /// `pins` is `(sda, scl)` and must be `(18, 19)` on the ATmega328P or
    /// `(20, 21)` on the ATmega2560. Both pins are configured as inputs; the
    /// bus relies on external pull-up resistors and the peripheral drives the
    /// lines low itself.
    ///
    /// The bit rate is selected with the smallest prescaler that can represent
    /// `freq` in the `TWBR` register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unknown id or mismatched
    /// pins, [`Error::InvalidFrequency`] when the frequency is zero or cannot
    /// be reached, and any error reported while configuring a pin.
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

        let i2c = Self {
            regs: device::TWI::ptr(),
            _pins: pins,
            freq: actual,
        };
        i2c.init_hardware(twbr, prescaler);

        Ok(i2c)
    }

    /// Changes the SCL frequency.
    ///
    /// The peripheral is disabled while the divider registers are updated and
    /// re-enabled afterwards. Do not call this while a transfer is in
    /// progress.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFrequency`] when the frequency is zero or
    /// cannot be reached. The previous frequency stays active in that case.
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let (twbr, prescaler, actual) = settings(freq)?;

        apply_frequency(self.regs(), twbr, prescaler);
        self.freq = actual;

        Ok(())
    }

    /// Returns the actual SCL frequency.
    ///
    /// The actual clock can be slightly slower than requested because `TWBR`
    /// is truncated.
    pub fn get_freq(&self) -> Frequency {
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
        let result = self.write_inner(address, bytes);

        self.stop();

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
        let result = self.read_inner(address, buffer);

        self.stop();

        result
    }

    /// Performs a write followed by a repeated START and a read.
    ///
    /// This is the usual way to read a register: the write phase selects the
    /// register, the repeated START keeps the bus owned by the master, and
    /// the read phase fetches the data. A single STOP terminates the
    /// combined transfer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidAddress`] for an address above `0x7F`,
    /// [`Error::Nack`] when the slave rejects the address or a byte,
    /// [`Error::Busy`] for a bus or arbitration error, and [`Error::Timeout`]
    /// when the hardware does not finish in time.
    pub fn write_read(&mut self, address: u8, write: &[u8], read: &mut [u8]) -> Result<()> {
        let address = check_address(address)?;
        let result = self.write_read_inner(address, write, read);

        self.stop();

        result
    }

    /// Returns the PAC register block of the peripheral.
    fn regs(&self) -> &Regs {
        // SAFETY: `self.regs` is the PAC pointer constant for TWI0, which is
        // a static hardware mapping and exists exactly once.
        unsafe { &*self.regs }
    }

    /// Waits for `expected` in the status register with a fixed bound.
    fn wait_status(&self, expected: u8) -> Result<()> {
        let regs = self.regs();

        for _ in 0..WAIT_LIMIT {
            if regs.twcr().read().twint().bit_is_set() {
                let status = regs.twsr().read().bits() & 0xF8;

                return if status == expected {
                    Ok(())
                } else {
                    Err(status_error(status))
                };
            }
        }

        Err(Error::Timeout)
    }

    /// Sends a START or repeated START condition.
    fn start(&self, repeated: bool) -> Result<()> {
        self.regs()
            .twcr()
            .write(|w| w.twen().set_bit().twsta().set_bit().twint().set_bit());

        if repeated {
            self.wait_status(STATUS_RESTART)
        } else {
            self.wait_status(STATUS_START)
        }
    }

    /// Sends a STOP condition.
    fn stop(&self) {
        self.regs()
            .twcr()
            .write(|w| w.twen().set_bit().twsto().set_bit().twint().set_bit());
    }

    /// Sends SLA plus the direction bit and waits for an acknowledgement.
    fn send_address(&self, address: u8, reading: bool) -> Result<()> {
        let byte = (address << 1) | reading as u8;

        // SAFETY: TWDR is a plain data register that accepts any byte value.
        self.regs().twdr().write(|w| unsafe { w.bits(byte) });
        self.regs()
            .twcr()
            .write(|w| w.twen().set_bit().twint().set_bit());

        if reading {
            self.wait_status(STATUS_SLAVE_READ_ACK)
        } else {
            self.wait_status(STATUS_SLAVE_WRITE_ACK)
        }
    }

    /// Sends one data byte and waits for the acknowledgement.
    fn send_byte(&self, byte: u8) -> Result<()> {
        // SAFETY: TWDR is a plain data register that accepts any byte value.
        self.regs().twdr().write(|w| unsafe { w.bits(byte) });
        self.regs()
            .twcr()
            .write(|w| w.twen().set_bit().twint().set_bit());

        self.wait_status(STATUS_DATA_ACK)
    }

    /// Receives one byte, acknowledging it when `ack` is set.
    fn receive_byte(&self, ack: bool) -> Result<u8> {
        let regs = self.regs();

        regs.twcr().write(|w| {
            let w = w.twen().set_bit().twint().set_bit();

            if ack {
                w.twea().set_bit()
            } else {
                w.twea().clear_bit()
            }
        });

        self.wait_status(if ack {
            STATUS_READ_ACK
        } else {
            STATUS_READ_NACK
        })?;

        Ok(regs.twdr().read().bits())
    }

    /// Write phase without the trailing STOP.
    fn write_inner(&self, address: u8, bytes: &[u8]) -> Result<()> {
        self.start(false)?;
        self.send_address(address, false)?;

        for &byte in bytes {
            self.send_byte(byte)?;
        }

        Ok(())
    }

    /// Read phase without the trailing STOP.
    fn read_inner(&self, address: u8, buffer: &mut [u8]) -> Result<()> {
        self.start(false)?;
        self.send_address(address, true)?;

        let last = buffer.len().saturating_sub(1);

        for (index, slot) in buffer.iter_mut().enumerate() {
            *slot = self.receive_byte(index < last)?;
        }

        Ok(())
    }

    /// Combined write/read phase without the trailing STOP.
    fn write_read_inner(&self, address: u8, write: &[u8], read: &mut [u8]) -> Result<()> {
        self.start(false)?;
        self.send_address(address, false)?;

        for &byte in write {
            self.send_byte(byte)?;
        }

        self.start(true)?;
        self.send_address(address, true)?;

        let last = read.len().saturating_sub(1);

        for (index, slot) in read.iter_mut().enumerate() {
            *slot = self.receive_byte(index < last)?;
        }

        Ok(())
    }

    /// Disables the peripheral, applies the divider and enables it again.
    fn init_hardware(&self, twbr: u8, prescaler: u8) {
        apply_frequency(self.regs(), twbr, prescaler);
    }
}

impl Drop for I2c {
    fn drop(&mut self) {
        self.regs().twcr().write(|w| w.twen().clear_bit());
    }
}

/// Writes the TWI divider registers and enables the peripheral.
fn apply_frequency(regs: &Regs, twbr: u8, prescaler: u8) {
    regs.twcr().write(|w| w.twen().clear_bit());

    // SAFETY: `twbr` is in the 0..=255 range of the 8-bit register.
    regs.twbr().write(|w| unsafe { w.bits(twbr) });

    regs.twsr().write(|w| match prescaler {
        0 => w.twps().prescaler_1(),
        1 => w.twps().prescaler_4(),
        2 => w.twps().prescaler_16(),
        _ => w.twps().prescaler_64(),
    });

    regs.twcr().write(|w| w.twen().set_bit());
}
