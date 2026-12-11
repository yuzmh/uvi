//! Per-chip register addresses, pin maps and peripheral availability.
//!
//! Exactly one MCU module is compiled. The raw drivers in this crate read all
//! device-dependent data from here, so supporting a new classic AVR means
//! adding one module and its Cargo feature, not editing every driver.
//!
//! Addresses are data-space addresses taken from the vendor ATDF files that
//! `avr-device` also generates its PAC from. USART, SPI and TWI register
//! blocks keep the classic AVR layout, so a base address is enough for those
//! drivers.

/// A pin's `PINx` register address and its one-hot bit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "gpio")]
pub struct Pin {
    /// Data-space address of `PINx`; `DDRx` is at `reg + 1` and `PORTx` at
    /// `reg + 2`.
    pub reg: u16,
    /// One-hot bit inside the port.
    pub mask: u8,
}

#[cfg(feature = "gpio")]
impl Pin {
    /// Builds a pin from a port base address and a bit index.
    pub const fn at(reg: u16, bit: u8) -> Self {
        Self {
            reg,
            mask: 1 << bit,
        }
    }
}

/// A USART instance.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "uart")]
pub struct Uart {
    /// Address of `UCSRxA`.
    pub base: u16,
}

/// The ADC multiplexer layout of the selected device.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg(feature = "adc")]
pub enum AdcKind {
    /// Three-bit `MUX`, one `DIDR0` register.
    Classic,
    /// Three-bit `MUX`, `MUX5` in `ADCSRB`, two `DIDR` registers.
    Mega,
    /// Five-bit `MUX`, `MUX5` in `ADCSRB`, two `DIDR` registers.
    Usb,
}

/// ADC register addresses.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "adc")]
pub struct Adc {
    /// `ADMUX`.
    pub admux: u16,
    /// `ADCSRA`.
    pub adcsra: u16,
    /// `ADCSRB`.
    pub adcsrb: u16,
    /// 16-bit result register (`ADC`/`ADCL`).
    pub data: u16,
    /// `DIDR0`.
    pub didr0: u16,
    /// Second digital-input register, or `0` when the device has none.
    pub didr1: u16,
    /// Multiplexer layout.
    pub kind: AdcKind,
}

/// A timer/counter used by PWM or by the hardware timer driver.
#[derive(Clone, Copy, Debug)]
#[cfg(any(feature = "pwm", feature = "timer"))]
pub struct Timer {
    /// `TCCRxA`.
    pub control_a: u16,
    /// `TCCRxB`.
    pub control_b: u16,
    /// `TCNTx`.
    #[cfg(feature = "timer")]
    pub counter: u16,
    /// `OCRxA`, `OCRxB`, `OCRxC`; `0` marks an absent channel.
    pub compare: [u16; 3],
    /// `ICRx`, or `0` for an 8-bit timer.
    #[cfg(feature = "pwm")]
    pub top: u16,
    /// `true` for a 16-bit timer.
    #[cfg(any(feature = "pwm", feature = "timer"))]
    pub wide: bool,
    /// `(TOP, output period)` for a timer without a controllable `TOP`.
    #[cfg(feature = "pwm")]
    pub fixed: Option<(u16, u32)>,
}

/// EEPROM register addresses.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "eeprom")]
pub struct Eeprom {
    /// `EECR`.
    pub eecr: u16,
    /// `EEDR`.
    pub eedr: u16,
    /// `EEARL`; the high byte follows.
    pub eear: u16,
    /// Number of addressable bytes.
    pub capacity: u16,
}

/// Flash geometry and controller address.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "flash")]
pub struct Flash {
    /// I/O-space address of `SPMCSR` for the `out` instruction.
    pub spmcsr: u8,
    /// Program-memory size in bytes.
    pub capacity: u32,
    /// Page size in bytes.
    pub page: u16,
    /// `true` when reading above 64 KiB needs `RAMPZ` and `elpm`.
    pub rampz: bool,
}

/// Power-reduction registers.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "power")]
pub struct Power {
    /// `PRR`/`PRR0` address.
    pub prr0: u16,
    /// `PRR1` address, or `0` when the device has none.
    pub prr1: u16,
}

/// Sleep-control register and its field layout.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "power")]
pub struct Sleep {
    /// `SMCR` on classic devices, `MCUCR` on reduced-core devices.
    pub reg: u16,
    /// Mask of the sleep-enable bit.
    pub se: u8,
    /// Shift of the `SM` field.
    pub shift: u8,
}

/// Address of the Timer0 interrupt-mask register.
#[cfg(feature = "timer")]
pub const fn timer0_mask() -> u16 {
    #[cfg(any(feature = "attiny85", feature = "attiny84"))]
    {
        0x59
    }

    #[cfg(not(any(feature = "attiny85", feature = "attiny84")))]
    {
        0x6E
    }
}

/// Number of slots the high-level PWM state table must hold.
#[cfg(feature = "pwm")]
pub const fn timer_slots() -> usize {
    chip::TIMER_SLOTS
}

/// Data-space address of `TIMSK1`, or the Timer1 interrupt mask on parts that
/// only have a shared `TIMSK`.
#[cfg(feature = "servo")]
pub const fn timer1_mask() -> u16 {
    #[cfg(feature = "attiny84")]
    {
        0x2C
    }

    #[cfg(feature = "attiny85")]
    {
        0x59
    }

    #[cfg(not(any(feature = "attiny84", feature = "attiny85")))]
    {
        0x6F
    }
}

/// Number of board pins.
#[cfg(feature = "gpio")]
pub const fn pin_count() -> u8 {
    chip::PIN_COUNT
}

/// Maps a board pin number.
#[cfg(feature = "gpio")]
pub const fn pin(number: u8) -> Option<Pin> {
    chip::pin(number)
}

/// Number of USART instances on the selected MCU.
#[cfg(feature = "uart")]
pub const fn uart_count() -> u8 {
    chip::UART_COUNT
}

/// Returns a USART instance.
#[cfg(feature = "uart")]
pub const fn uart(id: u8) -> Option<Uart> {
    chip::uart(id)
}

/// Returns the `(tx, rx)` board pins of a USART.
#[cfg(feature = "uart")]
pub const fn uart_pins(id: u8) -> Option<(u8, u8)> {
    chip::uart_pins(id)
}

/// Returns the SPI register block base.
#[cfg(feature = "spi")]
pub const fn spi() -> u16 {
    match chip::spi(0) {
        Some(base) => base,
        None => 0,
    }
}

/// Returns the `(sck, miso, mosi, cs)` board pins of the SPI bus.
#[cfg(feature = "spi")]
pub const fn spi_pins() -> Option<(u8, u8, u8, u8)> {
    chip::spi_pins(0)
}

/// Returns the TWI register block base.
#[cfg(feature = "i2c")]
pub const fn twi() -> u16 {
    match chip::twi(0) {
        Some(base) => base,
        None => 0,
    }
}

/// Returns the `(sda, scl)` board pins of the TWI bus.
#[cfg(feature = "i2c")]
pub const fn twi_pins() -> Option<(u8, u8)> {
    chip::twi_pins(0)
}

/// Returns the ADC register addresses.
///
/// The `adc` feature is rejected at compile time on parts without an ADC, so
/// the dummy value is unreachable in a firmware build.
#[cfg(feature = "adc")]
pub const fn adc() -> Adc {
    match chip::adc(0) {
        Some(adc) => adc,
        None => Adc {
            admux: 0,
            adcsra: 0,
            adcsrb: 0,
            data: 0,
            didr0: 0,
            didr1: 0,
            kind: AdcKind::Classic,
        },
    }
}

/// Maps a board pin number to an ADC channel.
#[cfg(feature = "adc")]
pub const fn adc_channel(number: u8) -> Option<u8> {
    chip::adc_channel(number)
}

/// Returns a timer by number.
#[cfg(any(feature = "pwm", feature = "timer"))]
pub const fn timer(id: u8) -> Option<Timer> {
    chip::timer(id)
}

/// Maps a board pin number to `(timer, channel)`.
#[cfg(feature = "pwm")]
pub const fn pwm(number: u8) -> Option<(u8, u8)> {
    chip::pwm(number)
}

/// Returns the EEPROM register addresses.
#[cfg(feature = "eeprom")]
pub const fn eeprom() -> Eeprom {
    match chip::eeprom(0) {
        Some(eeprom) => eeprom,
        None => Eeprom {
            eecr: 0,
            eedr: 0,
            eear: 0,
            capacity: 0,
        },
    }
}

/// Returns the flash geometry.
#[cfg(feature = "flash")]
pub const fn flash() -> Flash {
    match chip::flash(0) {
        Some(flash) => flash,
        None => Flash {
            spmcsr: 0,
            capacity: 0,
            page: 0,
            rampz: false,
        },
    }
}

/// Returns the power-reduction registers.
#[cfg(feature = "power")]
pub const fn power() -> Power {
    chip::power()
}

/// Returns the sleep-control register.
#[cfg(feature = "power")]
pub const fn sleep() -> Sleep {
    chip::sleep()
}

/// Returns the watchdog control register address.
#[cfg(feature = "watchdog")]
pub const fn wdt() -> u16 {
    match chip::wdt(0) {
        Some(address) => address,
        None => 0,
    }
}

#[cfg(feature = "atmega328p")]
mod atmega328p;
#[cfg(feature = "atmega328p")]
use atmega328p as chip;

#[cfg(feature = "atmega328pb")]
mod atmega328pb;
#[cfg(feature = "atmega328pb")]
use atmega328pb as chip;

#[cfg(feature = "atmega2560")]
mod atmega2560;
#[cfg(feature = "atmega2560")]
use atmega2560 as chip;

#[cfg(feature = "atmega32u4")]
mod atmega32u4;
#[cfg(feature = "atmega32u4")]
use atmega32u4 as chip;

#[cfg(feature = "atmega16u4")]
mod atmega16u4;
#[cfg(feature = "atmega16u4")]
use atmega16u4 as chip;

#[cfg(feature = "atmega32u2")]
mod atmega32u2;
#[cfg(feature = "atmega32u2")]
use atmega32u2 as chip;

#[cfg(feature = "atmega1284p")]
mod atmega1284p;
#[cfg(feature = "atmega1284p")]
use atmega1284p as chip;

#[cfg(feature = "attiny85")]
mod attiny85;
#[cfg(feature = "attiny85")]
use attiny85 as chip;

#[cfg(feature = "attiny84")]
mod attiny84;
#[cfg(feature = "attiny84")]
use attiny84 as chip;

#[cfg(feature = "attiny88")]
mod attiny88;
#[cfg(feature = "attiny88")]
use attiny88 as chip;

/// Returns the name of the selected MCU.
#[must_use]
pub const fn name() -> &'static str {
    chip::NAME
}
