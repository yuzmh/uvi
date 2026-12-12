//! High-level SPI driver.
//!
//! [`Spi`] operates the single SPI peripheral of the selected MCU as a master
//! with MSB-first transfers. The four bus pins are owned by the driver; the
//! chip-select line is driven high on construction and can be toggled with
//! [`Spi::select`].
//!
//! All transfers are blocking and use no interrupts.

use una_hal::spi as hal;

use crate::arith::divmod_u32;
use crate::gpio::{Mode, Pin};
use crate::{Error, Frequency, Result};

/// `(sck, miso, mosi, cs)` pin numbers for the selected MCU.
const PIN_NUMBERS: (u8, u8, u8, u8) = hal::pins();

/// Clock divisors in the order of preference, fastest first.
///
/// Each entry is `(SPR bits, SPI2X, divisor)`.
const CLOCKS: [(u8, bool, u32); 7] = [
    (0, true, 2),
    (0, false, 4),
    (1, true, 8),
    (1, false, 16),
    (2, true, 32),
    (2, false, 64),
    (3, false, 128),
];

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

/// The clock polarity and phase of an SPI bus.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpiMode {
    /// Idle low, sample on the rising edge.
    Mode0,
    /// Idle low, sample on the falling edge.
    Mode1,
    /// Idle high, sample on the falling edge.
    Mode2,
    /// Idle high, sample on the rising edge.
    Mode3,
}

/// An SPI master.
pub struct Spi {
    pins: (Pin, Pin, Pin, Pin),
    freq: Frequency,
    mode: SpiMode,
}

impl Spi {
    /// Creates an SPI master.
    ///
    /// The pins must be the bus pins of the selected MCU: SCK/MISO/MOSI/CS are
    /// 13/12/11/10 on the `ATmega328P`, 15/14/16/17 on the `ATmega32U4`, and
    /// 52/50/51/53 on the `ATmega2560`. SCK, MOSI and CS become outputs, MISO
    /// becomes an input, and CS is driven high before the other outputs are
    /// enabled. The peripheral is enabled in master mode, MSB first, with the
    /// fastest clock that does not exceed `freq`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for mismatched pins,
    /// [`Error::InvalidFrequency`] when the request is zero or slower than
    /// `CPU_HZ / 128`, and any error reported while configuring a pin.
    pub fn new(
        sck: impl Into<Pin>,
        miso: impl Into<Pin>,
        mosi: impl Into<Pin>,
        cs: impl Into<Pin>,
        freq: Frequency,
    ) -> Result<Self> {
        let mut sck = sck.into();
        let mut miso = miso.into();
        let mut mosi = mosi.into();
        let mut cs = cs.into();
        let (sck_number, miso_number, mosi_number, cs_number) = PIN_NUMBERS;

        if sck.number() != sck_number
            || miso.number() != miso_number
            || mosi.number() != mosi_number
            || cs.number() != cs_number
        {
            return Err(Error::InvalidArgument);
        }

        let (spr, double, actual) = settings(freq)?;

        cs.mode(Mode::Output)?;
        cs.high();
        sck.mode(Mode::Output)?;
        mosi.mode(Mode::Output)?;
        miso.mode(Mode::Input)?;

        hal::init(spr, double);

        Ok(Self {
            pins: (sck, miso, mosi, cs),
            freq: actual,
            mode: SpiMode::Mode0,
        })
    }

    /// Changes the SPI clock.
    ///
    /// The fastest supported clock that does not exceed `freq` is selected
    /// and stored as the value returned by [`Spi::get_freq`]. Changing the
    /// clock while a transfer is in progress corrupts that transfer.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidFrequency`] when the request is zero or slower
    /// than `CPU_HZ / 128`. The previous clock stays active in that case.
    pub fn freq(&mut self, freq: Frequency) -> Result<()> {
        let (spr, double, actual) = settings(freq)?;

        hal::set_clock(spr, double);
        self.freq = actual;

        Ok(())
    }

    /// Returns the actual clock frequency.
    #[must_use]
    pub const fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Changes the clock polarity and phase.
    ///
    /// The change takes effect immediately and must only be made while no
    /// transfer is in progress.
    pub fn mode(&mut self, mode: SpiMode) {
        let (cpol, cpha) = polarity_phase(mode);

        hal::set_mode(cpol, cpha);
        self.mode = mode;
    }

    /// Returns the configured clock polarity and phase.
    #[must_use]
    pub const fn get_mode(&self) -> SpiMode {
        self.mode
    }

    /// Drives the chip-select line. `true` selects a device (line low).
    pub fn select(&mut self, selected: bool) {
        self.pins.3.write(!selected);
    }

    /// Clocks in one byte while sending `0xFF`.
    ///
    /// This is the usual way to receive from a slave that ignores the master
    /// output.
    #[must_use]
    pub fn read(&mut self) -> u8 {
        self.transfer(0xFF)
    }

    /// Sends one byte and discards the received one.
    pub fn write(&mut self, byte: u8) {
        let _ = self.transfer(byte);
    }

    /// Exchanges one byte with the slave.
    ///
    /// The function blocks until the shift register is empty. The
    /// corresponding chip-select line must already be asserted with
    /// [`Spi::select`].
    #[must_use]
    pub fn transfer(&mut self, byte: u8) -> u8 {
        hal::transfer(byte)
    }
}

impl Drop for Spi {
    fn drop(&mut self) {
        hal::disable();
        self.pins.3.high();
    }
}

/// Returns `(CPOL, CPHA)` for an SPI mode.
const fn polarity_phase(mode: SpiMode) -> (bool, bool) {
    match mode {
        SpiMode::Mode0 => (false, false),
        SpiMode::Mode1 => (false, true),
        SpiMode::Mode2 => (true, false),
        SpiMode::Mode3 => (true, true),
    }
}

/// Chooses the fastest clock that does not exceed `freq`.
fn settings(freq: Frequency) -> Result<(u8, bool, Frequency)> {
    let target = freq.as_hz();
    let slowest = cpu_hz() >> 7;

    if target == 0 || target < slowest {
        return Err(Error::InvalidFrequency);
    }

    for &(spr, double, divisor) in &CLOCKS {
        let actual = divmod_u32(cpu_hz(), divisor).0;

        if actual <= target {
            return Ok((spr, double, Frequency::from_hz(actual)));
        }
    }

    Err(Error::InvalidFrequency)
}
