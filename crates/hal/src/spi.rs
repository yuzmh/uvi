//! Serial peripheral interface.
//!
//! The driver operates the single SPI peripheral of the selected MCU as a
//! master with MSB-first transfers. All transfers are blocking: a byte is
//! shifted out completely before the function returns.
//!
//! The four bus pins are owned by [`Spi`]. The chip-select pin is driven high
//! when the driver is created and can be toggled with [`Spi::select`].

use una_core::{Error, Frequency, Result};

use crate::clock::CPU_HZ;
use crate::gpio::{Mode, Pin};
use crate::interrupts;
use crate::pac::device;

/// The register block of the SPI peripheral.
type Regs = device::spi::RegisterBlock;

/// `(sck, miso, mosi, cs)` pin numbers for the selected MCU.
#[cfg(feature = "atmega328p")]
const PIN_NUMBERS: (u8, u8, u8, u8) = (13, 12, 11, 10);

/// `(sck, miso, mosi, cs)` pin numbers for the selected MCU.
#[cfg(feature = "atmega2560")]
const PIN_NUMBERS: (u8, u8, u8, u8) = (52, 50, 51, 53);

/// Data register of the port that contains the chip-select pin.
///
/// The CS pin is PB2 (Arduino 10) on the ATmega328P and PB0 (Arduino 53) on
/// the ATmega2560; both ports have their data register at `0x25`.
const CS_PORT: u16 = 0x25;

/// Bit of the chip-select pin inside [`CS_PORT`].
#[cfg(feature = "atmega328p")]
const CS_BIT: u8 = 2;

/// Bit of the chip-select pin inside [`CS_PORT`].
#[cfg(feature = "atmega2560")]
const CS_BIT: u8 = 0;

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

/// The pins of an SPI bus.
pub struct SpiPins {
    /// Serial clock output.
    pub sck: Pin,
    /// Master-in slave-out input.
    pub miso: Pin,
    /// Master-out slave-in output.
    pub mosi: Pin,
    /// Active-low chip select output.
    pub cs: Pin,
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
    regs: *const Regs,
    _pins: SpiPins,
    freq: Frequency,
    mode: SpiMode,
}

impl Spi {
    /// Creates an SPI master.
    ///
    /// `pins` must contain the bus pins of the selected MCU: SCK/MISO/MOSI/CS
    /// are 13/12/11/10 on the ATmega328P and 52/50/51/53 on the ATmega2560.
    /// SCK, MOSI and CS become outputs, MISO becomes an input, and CS is
    /// driven high before it is turned into an output so no device sees a
    /// glitch. The SPI peripheral is enabled in master mode, MSB first, with
    /// the fastest clock that does not exceed `freq`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidArgument`] for an unknown id or mismatched
    /// pins, [`Error::InvalidFrequency`] when the request is zero or slower
    /// than `CPU_HZ / 128`, and any error reported while configuring a pin.
    pub fn new(id: u8, mut pins: SpiPins, freq: Frequency) -> Result<Self> {
        if id != 0 {
            return Err(Error::InvalidArgument);
        }

        let (sck, miso, mosi, cs) = PIN_NUMBERS;

        if pins.sck.number() != sck
            || pins.miso.number() != miso
            || pins.mosi.number() != mosi
            || pins.cs.number() != cs
        {
            return Err(Error::InvalidArgument);
        }

        let (spr, double, actual) = settings(freq)?;

        write_cs(true);
        pins.cs.mode(Mode::Output)?;
        pins.sck.mode(Mode::Output)?;
        pins.mosi.mode(Mode::Output)?;
        pins.miso.mode(Mode::Input)?;

        let spi = Self {
            regs: device::SPI::ptr(),
            _pins: pins,
            freq: actual,
            mode: SpiMode::Mode0,
        };
        spi.init_hardware(spr, double, SpiMode::Mode0);

        Ok(spi)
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
        let regs = self.regs();

        apply_clock(regs, spr, double);
        self.freq = actual;

        Ok(())
    }

    /// Returns the actual clock frequency.
    pub fn get_freq(&self) -> Frequency {
        self.freq
    }

    /// Changes the clock polarity and phase.
    ///
    /// The change takes effect immediately and must only be made while no
    /// transfer is in progress.
    pub fn mode(&mut self, mode: SpiMode) {
        self.mode = mode;
        apply_mode(self.regs(), mode);
    }

    /// Returns the configured clock polarity and phase.
    pub fn get_mode(&self) -> SpiMode {
        self.mode
    }

    /// Drives the chip-select line. `true` selects a device (line low).
    ///
    /// The port bit is updated with interrupts disabled so a handler that
    /// touches the same port cannot lose the update.
    pub fn select(&mut self, selected: bool) {
        write_cs(!selected);
    }

    /// Clocks in one byte while sending `0xFF`.
    ///
    /// This is the usual way to receive from a slave that ignores the master
    /// output.
    pub fn read(&mut self) -> u8 {
        self.transfer(0xFF)
    }

    /// Sends one byte and discards the received one.
    pub fn write(&mut self, byte: u8) {
        self.transfer(byte);
    }

    /// Exchanges one byte with the slave.
    ///
    /// The function blocks until the shift register is empty. The
    /// corresponding chip-select line must already be asserted with
    /// [`Spi::select`].
    pub fn transfer(&mut self, byte: u8) -> u8 {
        let regs = self.regs();

        // SAFETY: SPDR is a plain data register that accepts any byte value.
        regs.spdr().write(|w| unsafe { w.bits(byte) });

        while regs.spsr().read().spif().bit_is_clear() {}

        regs.spdr().read().bits()
    }

    /// Returns the PAC register block of the peripheral.
    fn regs(&self) -> &Regs {
        // SAFETY: `self.regs` is the PAC pointer constant for SPI0. The
        // peripheral exists exactly once, so the reference stays valid.
        unsafe { &*self.regs }
    }

    /// Enables the peripheral and applies the initial mode and clock.
    fn init_hardware(&self, spr: u8, double: bool, mode: SpiMode) {
        let regs = self.regs();
        let (cpol, cpha) = polarity_phase(mode);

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
                .bit(cpol)
                .cpha()
                .bit(cpha)
        });

        apply_clock(regs, spr, double);
    }
}

/// Returns `(CPOL, CPHA)` for an SPI mode.
fn polarity_phase(mode: SpiMode) -> (bool, bool) {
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

    if target == 0 || target < CPU_HZ / 128 {
        return Err(Error::InvalidFrequency);
    }

    for &(spr, double, divisor) in CLOCKS.iter() {
        let actual = CPU_HZ / divisor;

        if actual <= target {
            return Ok((spr, double, Frequency::from_hz(actual)));
        }
    }

    Err(Error::InvalidFrequency)
}

/// Applies the clock select bits.
fn apply_clock(regs: &Regs, spr: u8, double: bool) {
    regs.spcr().modify(|_, w| match spr {
        0 => w.spr().fosc_4_2(),
        1 => w.spr().fosc_16_8(),
        2 => w.spr().fosc_64_32(),
        _ => w.spr().fosc_128_64(),
    });

    regs.spsr().write(|w| w.spi2x().bit(double));
}

/// Applies the clock polarity and phase bits.
fn apply_mode(regs: &Regs, mode: SpiMode) {
    let (cpol, cpha) = polarity_phase(mode);

    regs.spcr()
        .modify(|_, w| w.cpol().bit(cpol).cpha().bit(cpha));
}

/// Drives the chip-select pin, where `high` deasserts it.
fn write_cs(high: bool) {
    interrupts::free(|| {
        let port = CS_PORT as *mut u8;

        // SAFETY: `CS_PORT` is the data register of the port that holds the
        // validated CS pin. The read-modify-write only changes `CS_BIT`, and
        // it runs with interrupts disabled.
        unsafe {
            let mut value = core::ptr::read_volatile(port);

            if high {
                value |= 1 << CS_BIT;
            } else {
                value &= !(1 << CS_BIT);
            }

            core::ptr::write_volatile(port, value);
        }
    });
}
