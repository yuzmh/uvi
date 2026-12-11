//! Analog-to-digital conversion.
//!
//! The driver performs blocking single conversions. `AVcc` is used as the
//! reference, so the measured voltage equals `ADC / 1023 * AVcc` with `ADC` in
//! `0..=1023`; the result is right adjusted (ADLAR is cleared). `AVcc` is
//! assumed to be a stable analog supply, typically 5 V or 3.3 V. The
//! conversion clock is the CPU clock divided by 128, which keeps the ADC clock
//! in its recommended range for the default 16 MHz parts.
//!
//! Each conversion waits for the hardware, so a call to [`Adc::read`] blocks
//! for roughly 13 ADC clock cycles (about 100 us at 16 MHz / 128). The driver is
//! not reentrant: do not call [`Adc::read`] from an interrupt handler while the
//! main program may also be converting.

#[cfg(not(feature = "gpio"))]
compile_error!("the `adc` feature requires the `gpio` feature");

use crate::gpio::{Mode, Pin};
use crate::interrupts;
use crate::pac::device::{ADC, adc};
use una_core::{Error, Result};

/// Control register value with the ADC enabled and the prescaler set to 128.
const ADCSRA_CONFIG: u8 = 0x80 | 0x07;

/// The start-conversion bit in `ADCSRA`.
const ADSC: u8 = 0x40;

/// The AVcc reference selection in `ADMUX`.
const REFS_AVCC: u8 = 0x40;

/// Returns the ADC register block.
#[inline(always)]
fn regs() -> &'static adc::RegisterBlock {
    // SAFETY: `ADC::ptr()` is the fixed data-space address of the ADC block.
    // The pointer is valid for the whole program and is only used for MMIO.
    unsafe { &*ADC::ptr() }
}

/// Maps an Arduino pin number to an ADC channel.
fn channel(number: u8) -> Result<u8> {
    #[cfg(feature = "atmega328p")]
    {
        if (14..=19).contains(&number) {
            Ok(number - 14)
        } else {
            Err(Error::InvalidPin)
        }
    }

    #[cfg(feature = "atmega2560")]
    {
        if (54..=61).contains(&number) {
            Ok(number - 54)
        } else if (62..=69).contains(&number) {
            Ok(8 + (number - 62))
        } else {
            Err(Error::InvalidPin)
        }
    }
}

/// Selects the analog channel in `ADMUX` and, on the ATmega2560, `MUX5`.
fn select_channel(channel: u8) {
    let regs = regs();

    regs.admux().write(|w|
            // SAFETY: all eight bits of `ADMUX` are defined; REFS selects AVcc
            // and ADLAR is cleared for a right-adjusted result.
            unsafe { w.bits(REFS_AVCC | (channel & 0x07)) });

    #[cfg(feature = "atmega2560")]
    regs.adcsrb().modify(|r, w| {
        let mux5 = (channel >> 3) & 0x01;
        // SAFETY: the remaining bits of `ADCSRB` keep their current values.
        unsafe { w.bits((r.bits() & !0x08) | (mux5 << 3)) }
    });

    #[cfg(feature = "atmega2560")]
    {
        // Disable the digital input buffer of the selected channel so the pin
        // presents the least possible load to the analog source.
        if channel < 8 {
            regs.didr0().modify(|r, w|
                    // SAFETY: only the bit for this channel is changed.
                    unsafe { w.bits(r.bits() | (1 << channel)) });
        } else {
            regs.didr2().modify(|r, w|
                    // SAFETY: only the bit for this channel is changed.
                    unsafe { w.bits(r.bits() | (1 << (channel - 8))) });
        }
    }

    #[cfg(feature = "atmega328p")]
    regs.didr0().modify(|r, w|
            // SAFETY: only the bit for this channel is changed.
            unsafe { w.bits(r.bits() | (1 << channel)) });
}

/// Starts one conversion and waits until the hardware clears `ADSC`.
fn convert() -> u16 {
    let regs = regs();

    regs.adcsra().modify(|r, w|
        // SAFETY: only the start-conversion bit is set; all other control bits
        // keep their configured values.
        unsafe { w.bits(r.bits() | ADSC) });

    while regs.adcsra().read().bits() & ADSC != 0 {
        core::hint::spin_loop();
    }

    // The 16-bit data register is read in one operation, which also releases
    // the lock on `ADCL`.
    regs.adc().read().bits()
}

/// A blocking single-ended analog input.
///
/// The pin is configured as a plain input without a pull-up and stays owned by
/// the driver for its whole lifetime.
#[derive(Debug)]
pub struct Adc {
    _pin: Pin,
    channel: u8,
}

impl Adc {
    /// Claims an analog-capable pin and prepares the ADC.
    ///
    /// The pin must be an analog input of the selected MCU: `14..=19` on the
    /// ATmega328P and `54..=69` on the ATmega2560. One dummy conversion is run
    /// so the first call to [`Adc::read`] returns a valid sample. Returns
    /// [`Error::InvalidPin`] for a pin that has no ADC channel.
    pub fn new(pin: Pin) -> Result<Self> {
        let channel = channel(pin.number())?;
        let mut pin = pin;
        pin.mode(Mode::Input)?;

        interrupts::free(|| {
            select_channel(channel);
            let regs = regs();
            regs.adcsra().write(|w|
                // SAFETY: enables the ADC with the /128 prescaler, clears the
                // start bit and leaves auto-trigger and interrupts disabled.
                unsafe { w.bits(ADCSRA_CONFIG) });

            // Discard the first conversion after enabling the ADC.
            let _ = convert();
        });

        Ok(Self { _pin: pin, channel })
    }

    /// Performs a blocking conversion on the owned pin.
    ///
    /// The returned value is a right-adjusted 10-bit sample in `0..=1023`
    /// relative to the AVcc reference. The call waits for the conversion to
    /// finish; it does not time out.
    pub fn read(&mut self) -> u16 {
        select_channel(self.channel);
        convert()
    }

    /// Returns the resolution of the converter in bits.
    ///
    /// This is always 10 for the integrated AVR ADC.
    pub const fn resolution(&self) -> u8 {
        10
    }
}
