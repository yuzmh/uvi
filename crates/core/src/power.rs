//! High-level sleep and power management.
//!
//! [`Power::sleep`] stops the CPU and selected clocks until a wake source
//! fires. [`Power::set`] gates the clock of unused peripherals to lower the
//! supply current while the CPU is awake.

use uvi_hal::power as hw;

/// A sleep mode supported by the selected MCU.
///
/// The discriminants are the `SM` field values of `SMCR`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SleepMode {
    /// Stops the CPU clock but keeps every peripheral running.
    Idle = 0,
    /// Stops the CPU and the I/O clock to reduce ADC noise.
    AdcNoiseReduction = 1,
    /// Stops every clock except the asynchronous wake sources.
    ///
    /// The main clock is stopped, so only an external interrupt, a TWI address
    /// match, or the watchdog can wake the MCU. This is the lowest-power mode
    /// that retains memory.
    PowerDown = 2,
    /// Stops the main clock but keeps the asynchronous timer running.
    ///
    /// Timer counter 2 keeps running on the `ATmega328P` and `ATmega2560`;
    /// timer counter 4 keeps running on the `ATmega32U4`.
    PowerSave = 3,
    /// Stops the main clock while the crystal oscillator keeps running, which
    /// allows a fast wake-up.
    Standby = 6,
    /// Like [`SleepMode::Standby`] and additionally keeps the asynchronous
    /// timer running.
    ExtendedStandby = 7,
}

/// A peripheral whose clock can be gated through the power reduction register.
///
/// Variants that the selected MCU does not implement are ignored by
/// [`Power::set`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Peripheral {
    /// The analog-to-digital converter.
    Adc,
    /// The serial peripheral interface.
    Spi,
    /// The two-wire (I2C) interface.
    Twi,
    /// USART 0.
    Usart0,
    /// USART 1.
    Usart1,
    /// USART 2.
    Usart2,
    /// USART 3.
    Usart3,
    /// Timer/counter 0.
    Timer0,
    /// Timer/counter 1.
    Timer1,
    /// Timer/counter 2.
    Timer2,
    /// Timer/counter 3.
    Timer3,
    /// Timer/counter 4.
    Timer4,
    /// Timer/counter 5.
    Timer5,
    /// The USB controller.
    Usb,
}

/// Power-management entry points.
#[derive(Clone, Copy, Debug)]
pub struct Power;

impl Power {
    /// Puts the MCU into `mode` until a wake source fires.
    ///
    /// The caller must enable the interrupt that should wake the MCU *and*
    /// global interrupts before calling this function, otherwise the MCU stays
    /// asleep until it is reset. Wake sources that work in every mode are
    /// external level interrupts, the TWI address match, and the watchdog; the
    /// other peripherals only wake the MCU when their clock is still running in
    /// the selected mode.
    ///
    /// # Side effects
    ///
    /// Sets the sleep-enable bit, executes the `sleep` instruction, and clears
    /// the sleep-enable bit again after the wake-up. The selected sleep mode is
    /// left in the control register.
    pub fn sleep(mode: SleepMode) {
        hw::sleep(mode as u8);
    }

    /// Removes or restores power for `peripheral`.
    ///
    /// `enabled = true` sets the matching power-reduction bit, which
    /// **removes** the clock and power from the peripheral to save energy.
    /// `enabled = false` clears the bit and restores the peripheral. Pass `true`
    /// only while the peripheral is unused; its registers must not be accessed
    /// until power is restored, and some peripherals need a settling time after
    /// it. A peripheral that the selected MCU does not provide is ignored.
    pub fn set(peripheral: Peripheral, enabled: bool) {
        if let Some((index, mask)) = peripheral.bit() {
            hw::set_pr(index, mask, enabled);
        }
    }
}

impl Peripheral {
    /// Returns the power-reduction register index and bit mask.
    const fn bit(self) -> Option<(u8, u8)> {
        #[cfg(feature = "atmega328p")]
        {
            Self::bit_328p(self)
        }

        #[cfg(feature = "atmega328pb")]
        {
            Self::bit_328pb(self)
        }

        #[cfg(feature = "atmega2560")]
        {
            Self::bit_2560(self)
        }

        #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
        {
            Self::bit_usb(self)
        }

        #[cfg(feature = "atmega32u2")]
        {
            Self::bit_32u2(self)
        }

        #[cfg(feature = "atmega1284p")]
        {
            Self::bit_1284p(self)
        }

        #[cfg(any(feature = "attiny85", feature = "attiny84"))]
        {
            Self::bit_tiny(self)
        }

        #[cfg(feature = "attiny88")]
        {
            Self::bit_tiny88(self)
        }

        #[cfg(not(any(
            feature = "atmega328p",
            feature = "atmega328pb",
            feature = "atmega2560",
            feature = "atmega32u4",
            feature = "atmega16u4",
            feature = "atmega32u2",
            feature = "atmega1284p",
            feature = "attiny85",
            feature = "attiny84",
            feature = "attiny88"
        )))]
        {
            let _ = self;
            None
        }
    }

    /// Returns the bit on the `ATmega328P`.
    #[cfg(feature = "atmega328p")]
    const fn bit_328p(self) -> Option<(u8, u8)> {
        let mask = match self {
            Self::Adc => 0x01,
            Self::Usart0 => 0x02,
            Self::Spi => 0x04,
            Self::Timer1 => 0x08,
            Self::Timer0 => 0x20,
            Self::Timer2 => 0x40,
            Self::Twi => 0x80,
            _ => return None,
        };

        Some((0, mask))
    }

    /// Returns the bit on the `ATmega328PB`.
    #[cfg(feature = "atmega328pb")]
    const fn bit_328pb(self) -> Option<(u8, u8)> {
        let (index, mask) = match self {
            Self::Adc => (0, 0x01),
            Self::Usart0 => (0, 0x02),
            Self::Spi => (0, 0x04),
            Self::Timer1 => (0, 0x08),
            Self::Usart1 => (0, 0x10),
            Self::Timer0 => (0, 0x20),
            Self::Timer2 => (0, 0x40),
            Self::Twi => (0, 0x80),
            Self::Timer3 => (1, 0x01),
            Self::Timer4 => (1, 0x08),
            _ => return None,
        };

        Some((index, mask))
    }

    /// Returns the bit on the `ATmega2560`.
    #[cfg(feature = "atmega2560")]
    const fn bit_2560(self) -> Option<(u8, u8)> {
        let (index, mask) = match self {
            Self::Adc => (0, 0x01),
            Self::Usart0 => (0, 0x02),
            Self::Spi => (0, 0x04),
            Self::Timer1 => (0, 0x08),
            Self::Timer0 => (0, 0x20),
            Self::Timer2 => (0, 0x40),
            Self::Twi => (0, 0x80),
            Self::Usart1 => (1, 0x01),
            Self::Usart2 => (1, 0x02),
            Self::Usart3 => (1, 0x04),
            Self::Timer3 => (1, 0x08),
            Self::Timer4 => (1, 0x10),
            Self::Timer5 => (1, 0x20),
            Self::Usb => return None,
        };

        Some((index, mask))
    }

    /// Returns the bit on the USB AVRs.
    #[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
    const fn bit_usb(self) -> Option<(u8, u8)> {
        let (index, mask) = match self {
            Self::Adc => (0, 0x01),
            Self::Usart1 => (0, 0x02),
            Self::Spi => (0, 0x04),
            Self::Timer1 => (0, 0x08),
            Self::Timer0 => (0, 0x20),
            Self::Twi => (0, 0x80),
            Self::Timer3 => (1, 0x08),
            Self::Timer4 => (1, 0x10),
            Self::Usb => (1, 0x80),
            _ => return None,
        };

        Some((index, mask))
    }

    /// Returns the bit on the `ATmega16U2`/`ATmega32U2`.
    #[cfg(feature = "atmega32u2")]
    const fn bit_32u2(self) -> Option<(u8, u8)> {
        let (index, mask) = match self {
            Self::Timer1 => (0, 0x08),
            Self::Timer0 => (0, 0x20),
            Self::Spi => (0, 0x04),
            Self::Usart1 => (1, 0x01),
            Self::Usb => (1, 0x80),
            _ => return None,
        };

        Some((index, mask))
    }

    /// Returns the bit on the `ATmega1284P`.
    #[cfg(feature = "atmega1284p")]
    const fn bit_1284p(self) -> Option<(u8, u8)> {
        let (index, mask) = match self {
            Self::Adc => (0, 0x01),
            Self::Usart0 => (0, 0x02),
            Self::Spi => (0, 0x04),
            Self::Timer1 => (0, 0x08),
            Self::Usart1 => (0, 0x10),
            Self::Timer0 => (0, 0x20),
            Self::Timer2 => (0, 0x40),
            Self::Twi => (0, 0x80),
            Self::Timer3 => (1, 0x01),
            _ => return None,
        };

        Some((index, mask))
    }

    /// Returns the bit on the reduced-core `ATtiny` parts.
    #[cfg(any(feature = "attiny85", feature = "attiny84"))]
    const fn bit_tiny(self) -> Option<(u8, u8)> {
        let mask = match self {
            Self::Adc => 0x01,
            Self::Timer0 => 0x04,
            Self::Timer1 => 0x08,
            _ => return None,
        };

        Some((0, mask))
    }

    /// Returns the bit on the `ATtiny88`.
    #[cfg(feature = "attiny88")]
    const fn bit_tiny88(self) -> Option<(u8, u8)> {
        let mask = match self {
            Self::Adc => 0x01,
            Self::Spi => 0x04,
            Self::Timer1 => 0x08,
            Self::Timer0 => 0x20,
            Self::Twi => 0x80,
            _ => return None,
        };

        Some((0, mask))
    }
}
