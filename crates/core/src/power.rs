//! High-level sleep and power management.
//!
//! [`Power::sleep`] stops the CPU and selected clocks until a wake source
//! fires. [`Power::set`] gates the clock of unused peripherals to lower the
//! supply current while the CPU is awake.

use una_hal::power as hw;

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
    #[cfg(any(feature = "atmega328p", feature = "atmega2560"))]
    Usart0,
    /// Timer/counter 0.
    Timer0,
    /// Timer/counter 1.
    Timer1,
    /// Timer/counter 2.
    #[cfg(any(feature = "atmega328p", feature = "atmega2560"))]
    Timer2,
    /// Timer/counter 3.
    #[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
    Timer3,
    /// Timer/counter 4.
    #[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
    Timer4,
    /// Timer/counter 5.
    #[cfg(feature = "atmega2560")]
    Timer5,
    /// USART 1.
    #[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
    Usart1,
    /// USART 2.
    #[cfg(feature = "atmega2560")]
    Usart2,
    /// USART 3.
    #[cfg(feature = "atmega2560")]
    Usart3,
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
    /// left in `SMCR`.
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
    /// it.
    pub fn set(peripheral: Peripheral, enabled: bool) {
        #[cfg(feature = "atmega328p")]
        {
            hw::set_pr0(peripheral.mask(), enabled);
        }

        #[cfg(any(feature = "atmega32u4", feature = "atmega2560"))]
        {
            if peripheral.in_prr1() {
                hw::set_pr1(peripheral.mask(), enabled);
            } else {
                hw::set_pr0(peripheral.mask(), enabled);
            }
        }
    }
}

impl Peripheral {
    /// Returns the mask of the power-reduction bit on the `ATmega328P`.
    #[cfg(feature = "atmega328p")]
    const fn mask(self) -> u8 {
        match self {
            Self::Adc => 0x01,
            Self::Usart0 => 0x02,
            Self::Spi => 0x04,
            Self::Twi => 0x80,
            Self::Timer0 => 0x20,
            Self::Timer1 => 0x08,
            Self::Timer2 => 0x40,
        }
    }

    /// Returns the mask of the power-reduction bit on the `ATmega32U4`.
    ///
    /// `PRR0` and `PRR1` use independent bit numbering, so several entries
    /// share a mask; [`Peripheral::in_prr1`] selects the register.
    #[cfg(feature = "atmega32u4")]
    const fn mask(self) -> u8 {
        match self {
            Self::Adc => 0x01,
            Self::Usart1 => 0x02,
            Self::Spi => 0x04,
            Self::Timer1 | Self::Timer3 => 0x08,
            Self::Timer0 => 0x20,
            Self::Twi => 0x80,
            Self::Timer4 => 0x10,
        }
    }

    /// Returns the mask of the power-reduction bit on the `ATmega2560`.
    ///
    /// `PRR0` and `PRR1` use independent bit numbering, so several entries
    /// share a mask; [`Peripheral::in_prr1`] selects the register.
    #[cfg(feature = "atmega2560")]
    const fn mask(self) -> u8 {
        match self {
            Self::Adc | Self::Usart1 => 0x01,
            Self::Usart0 | Self::Usart2 => 0x02,
            Self::Spi | Self::Usart3 => 0x04,
            Self::Timer1 | Self::Timer3 => 0x08,
            Self::Timer4 => 0x10,
            Self::Timer0 | Self::Timer5 => 0x20,
            Self::Timer2 => 0x40,
            Self::Twi => 0x80,
        }
    }

    /// Returns `true` when the reduction bit lives in `PRR1`.
    #[cfg(feature = "atmega32u4")]
    const fn in_prr1(self) -> bool {
        matches!(self, Self::Timer3 | Self::Timer4)
    }

    /// Returns `true` when the reduction bit lives in `PRR1`.
    #[cfg(feature = "atmega2560")]
    const fn in_prr1(self) -> bool {
        matches!(
            self,
            Self::Timer3 | Self::Timer4 | Self::Timer5 | Self::Usart1 | Self::Usart2 | Self::Usart3
        )
    }
}
