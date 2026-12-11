//! Sleep modes and power reduction.
//!
//! [`Power::sleep`] stops the CPU and selected clocks until a wake source
//! fires. [`Power::set`] gates the clock of unused peripherals to lower the
//! supply current while the CPU is awake.

use crate::interrupts;
use crate::pac::device::CPU;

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
    /// Stops the main clock but keeps timer counter 2 running.
    PowerSave = 3,
    /// Stops the main clock while the crystal oscillator keeps running, which
    /// allows a fast wake-up.
    Standby = 6,
    /// Like [`SleepMode::Standby`] and additionally keeps timer counter 2
    /// running.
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
    Usart0,
    /// Timer/counter 0.
    Timer0,
    /// Timer/counter 1.
    Timer1,
    /// Timer/counter 2.
    Timer2,
    /// Timer/counter 3.
    #[cfg(feature = "atmega2560")]
    Timer3,
    /// Timer/counter 4.
    #[cfg(feature = "atmega2560")]
    Timer4,
    /// Timer/counter 5.
    #[cfg(feature = "atmega2560")]
    Timer5,
    /// USART 1.
    #[cfg(feature = "atmega2560")]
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
        let cpu = cpu();

        // SE (bit 0) and SM (bits 1..3). The discriminant of `SleepMode` is the
        // SM field value.
        //
        // SAFETY: the value only contains the SE and SM fields of `SMCR`; all
        // other bits are reserved.
        cpu.smcr()
            .write(|w| unsafe { w.bits(((mode as u8) << 1) | 1) });

        avr_device::asm::sleep();

        cpu.smcr().modify(|_, w| w.se().clear_bit());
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
        interrupts::free(|| {
            #[cfg(feature = "atmega328p")]
            {
                let register = cpu().prr();
                let next = apply(register.read().bits(), peripheral.mask(), enabled);

                // SAFETY: only the power-reduction bits are modified; every
                // other bit is preserved from the value just read.
                register.write(|w| unsafe { w.bits(next) });
            }

            #[cfg(feature = "atmega2560")]
            {
                if peripheral.in_prr1() {
                    let register = cpu().prr1();
                    let next = apply(register.read().bits(), peripheral.mask(), enabled);

                    // SAFETY: only the power-reduction bits are modified; every
                    // other bit is preserved from the value just read.
                    register.write(|w| unsafe { w.bits(next) });
                } else {
                    let register = cpu().prr0();
                    let next = apply(register.read().bits(), peripheral.mask(), enabled);

                    // SAFETY: only the power-reduction bits are modified; every
                    // other bit is preserved from the value just read.
                    register.write(|w| unsafe { w.bits(next) });
                }
            }
        });
    }
}

impl Peripheral {
    /// Returns the mask of the power-reduction bit on the ATmega328P.
    #[cfg(feature = "atmega328p")]
    const fn mask(self) -> u8 {
        match self {
            Self::Adc => 1 << 0,
            Self::Usart0 => 1 << 1,
            Self::Spi => 1 << 2,
            Self::Twi => 1 << 7,
            Self::Timer0 => 1 << 5,
            Self::Timer1 => 1 << 3,
            Self::Timer2 => 1 << 6,
        }
    }

    /// Returns the mask of the power-reduction bit on the ATmega2560.
    #[cfg(feature = "atmega2560")]
    const fn mask(self) -> u8 {
        match self {
            Self::Adc => 1 << 0,
            Self::Usart0 => 1 << 1,
            Self::Spi => 1 << 2,
            Self::Twi => 1 << 7,
            Self::Timer0 => 1 << 5,
            Self::Timer1 => 1 << 3,
            Self::Timer2 => 1 << 6,
            Self::Timer3 => 1 << 3,
            Self::Timer4 => 1 << 4,
            Self::Timer5 => 1 << 5,
            Self::Usart1 => 1 << 0,
            Self::Usart2 => 1 << 1,
            Self::Usart3 => 1 << 2,
        }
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

/// Sets or clears `mask` in a power reduction register.
#[inline(always)]
const fn apply(current: u8, mask: u8, enabled: bool) -> u8 {
    if enabled {
        current | mask
    } else {
        current & !mask
    }
}

/// Returns the CPU register block.
fn cpu() -> &'static crate::pac::device::cpu::RegisterBlock {
    // SAFETY: the CPU register block is a fixed memory-mapped peripheral. All
    // accesses go through the PAC's volatile register operations.
    unsafe { &*CPU::ptr() }
}
