//! Interrupt vector tables of the supported AVR microcontrollers.
//!
//! The tables are generated from the avr-libc device headers:
//!
//! * `ATmega328P`: `avr/iom328p.h`
//! * `ATmega32U4`: `avr/iom32u4.h`
//! * `ATmega2560`: `avr/iomxx0_1.h` (included by `avr/iom2560.h`)
//!
//! Each entry is the vector name without the `_vect_num` suffix and its
//! numeric index. Vector 0 is the reset vector and is intentionally absent:
//! `#[irq]` only binds peripheral interrupts.

/// The AVR microcontroller selected through Cargo features.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mcu {
    /// `ATmega328P`, as used by the Arduino Uno.
    Atmega328p,
    /// `ATmega328PB`, the 328P with extra peripherals.
    Atmega328pb,
    /// `ATmega32U4`, as used by the Arduino Leonardo.
    Atmega32u4,
    /// `ATmega16U4`, the 16 KiB variant of the 32U4.
    Atmega16u4,
    /// `ATmega2560`, as used by the Arduino Mega 2560.
    Atmega2560,
    /// `ATmega16U2`/`ATmega32U2`.
    Atmega32u2,
    /// `ATmega1284P`.
    Atmega1284p,
    /// `ATtiny85`.
    Attiny85,
    /// `ATtiny84`.
    Attiny84,
    /// `ATtiny88`.
    Attiny88,
}

impl Mcu {
    /// Returns the feature name of the selected MCU.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Atmega328p => "atmega328p",
            Self::Atmega328pb => "atmega328pb",
            Self::Atmega32u4 => "atmega32u4",
            Self::Atmega16u4 => "atmega16u4",
            Self::Atmega2560 => "atmega2560",
            Self::Atmega32u2 => "atmega32u2",
            Self::Atmega1284p => "atmega1284p",
            Self::Attiny85 => "attiny85",
            Self::Attiny84 => "attiny84",
            Self::Attiny88 => "attiny88",
        }
    }

    /// Returns the interrupt vector table of the selected MCU.
    fn table(self) -> &'static [(&'static str, u8)] {
        match self {
            Self::Atmega328p => ATMEGA328P_VECTORS,
            Self::Atmega328pb => ATMEGA328PB_VECTORS,
            Self::Atmega32u4 | Self::Atmega16u4 => ATMEGA32U4_VECTORS,
            Self::Atmega2560 => ATMEGA2560_VECTORS,
            Self::Atmega32u2 => ATMEGA32U2_VECTORS,
            Self::Atmega1284p => ATMEGA1284P_VECTORS,
            Self::Attiny85 => ATTINY85_VECTORS,
            Self::Attiny84 => ATTINY84_VECTORS,
            Self::Attiny88 => ATTINY88_VECTORS,
        }
    }
}

/// `ATmega328P` interrupt vectors (25 peripheral vectors).
static ATMEGA328P_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("PCINT0", 3),
    ("PCINT1", 4),
    ("PCINT2", 5),
    ("WDT", 6),
    ("TIMER2_COMPA", 7),
    ("TIMER2_COMPB", 8),
    ("TIMER2_OVF", 9),
    ("TIMER1_CAPT", 10),
    ("TIMER1_COMPA", 11),
    ("TIMER1_COMPB", 12),
    ("TIMER1_OVF", 13),
    ("TIMER0_COMPA", 14),
    ("TIMER0_COMPB", 15),
    ("TIMER0_OVF", 16),
    ("SPI_STC", 17),
    ("USART_RX", 18),
    ("USART_UDRE", 19),
    ("USART_TX", 20),
    ("ADC", 21),
    ("EE_READY", 22),
    ("ANALOG_COMP", 23),
    ("TWI", 24),
    ("SPM_READY", 25),
];

/// `ATmega32U4` interrupt vectors (34 peripheral vectors).
static ATMEGA32U4_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("INT2", 3),
    ("INT3", 4),
    ("INT6", 7),
    ("PCINT0", 9),
    ("USB_GEN", 10),
    ("USB_COM", 11),
    ("WDT", 12),
    ("TIMER1_CAPT", 16),
    ("TIMER1_COMPA", 17),
    ("TIMER1_COMPB", 18),
    ("TIMER1_COMPC", 19),
    ("TIMER1_OVF", 20),
    ("TIMER0_COMPA", 21),
    ("TIMER0_COMPB", 22),
    ("TIMER0_OVF", 23),
    ("SPI_STC", 24),
    ("USART1_RX", 25),
    ("USART1_UDRE", 26),
    ("USART1_TX", 27),
    ("ANALOG_COMP", 28),
    ("ADC", 29),
    ("EE_READY", 30),
    ("TIMER3_CAPT", 31),
    ("TIMER3_COMPA", 32),
    ("TIMER3_COMPB", 33),
    ("TIMER3_COMPC", 34),
    ("TIMER3_OVF", 35),
    ("TWI", 36),
    ("SPM_READY", 37),
    ("TIMER4_COMPA", 38),
    ("TIMER4_COMPB", 39),
    ("TIMER4_COMPD", 40),
    ("TIMER4_OVF", 41),
    ("TIMER4_FPF", 42),
];

/// `ATmega2560` interrupt vectors (56 peripheral vectors).
static ATMEGA2560_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("INT2", 3),
    ("INT3", 4),
    ("INT4", 5),
    ("INT5", 6),
    ("INT6", 7),
    ("INT7", 8),
    ("PCINT0", 9),
    ("PCINT1", 10),
    ("PCINT2", 11),
    ("WDT", 12),
    ("TIMER2_COMPA", 13),
    ("TIMER2_COMPB", 14),
    ("TIMER2_OVF", 15),
    ("TIMER1_CAPT", 16),
    ("TIMER1_COMPA", 17),
    ("TIMER1_COMPB", 18),
    ("TIMER1_COMPC", 19),
    ("TIMER1_OVF", 20),
    ("TIMER0_COMPA", 21),
    ("TIMER0_COMPB", 22),
    ("TIMER0_OVF", 23),
    ("SPI_STC", 24),
    ("USART0_RX", 25),
    ("USART0_UDRE", 26),
    ("USART0_TX", 27),
    ("ANALOG_COMP", 28),
    ("ADC", 29),
    ("EE_READY", 30),
    ("TIMER3_CAPT", 31),
    ("TIMER3_COMPA", 32),
    ("TIMER3_COMPB", 33),
    ("TIMER3_COMPC", 34),
    ("TIMER3_OVF", 35),
    ("USART1_RX", 36),
    ("USART1_UDRE", 37),
    ("USART1_TX", 38),
    ("TWI", 39),
    ("SPM_READY", 40),
    ("TIMER4_CAPT", 41),
    ("TIMER4_COMPA", 42),
    ("TIMER4_COMPB", 43),
    ("TIMER4_COMPC", 44),
    ("TIMER4_OVF", 45),
    ("TIMER5_CAPT", 46),
    ("TIMER5_COMPA", 47),
    ("TIMER5_COMPB", 48),
    ("TIMER5_COMPC", 49),
    ("TIMER5_OVF", 50),
    ("USART2_RX", 51),
    ("USART2_UDRE", 52),
    ("USART2_TX", 53),
    ("USART3_RX", 54),
    ("USART3_UDRE", 55),
    ("USART3_TX", 56),
];

/// `ATmega328PB` interrupt vectors.
static ATMEGA328PB_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("PCINT0", 3),
    ("PCINT1", 4),
    ("PCINT2", 5),
    ("WDT", 6),
    ("TIMER2_COMPA", 7),
    ("TIMER2_COMPB", 8),
    ("TIMER2_OVF", 9),
    ("TIMER1_CAPT", 10),
    ("TIMER1_COMPA", 11),
    ("TIMER1_COMPB", 12),
    ("TIMER1_OVF", 13),
    ("TIMER0_COMPA", 14),
    ("TIMER0_COMPB", 15),
    ("TIMER0_OVF", 16),
    ("SPI0_STC", 17),
    ("USART0_RX", 18),
    ("USART0_UDRE", 19),
    ("USART0_TX", 20),
    ("ADC", 21),
    ("EE_READY", 22),
    ("ANALOG_COMP", 23),
    ("TWI0", 24),
    ("USART0_START", 26),
    ("PCINT3", 27),
    ("USART1_RX", 28),
    ("USART1_UDRE", 29),
    ("USART1_TX", 30),
    ("USART1_START", 31),
    ("TIMER3_CAPT", 32),
    ("TIMER3_COMPA", 33),
    ("TIMER3_COMPB", 34),
    ("TIMER3_OVF", 35),
    ("CFD", 36),
    ("PTC_EOC", 37),
    ("PTC_WCOMP", 38),
    ("SPI1_STC", 39),
    ("TWI1", 40),
    ("TIMER4_CAPT", 41),
    ("TIMER4_COMPA", 42),
    ("TIMER4_COMPB", 43),
    ("TIMER4_OVF", 44),
];

/// `ATmega16U2`/`ATmega32U2` interrupt vectors.
static ATMEGA32U2_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("INT2", 3),
    ("INT3", 4),
    ("INT4", 5),
    ("INT5", 6),
    ("INT6", 7),
    ("INT7", 8),
    ("PCINT0", 9),
    ("PCINT1", 10),
    ("USB_GEN", 11),
    ("USB_COM", 12),
    ("WDT", 13),
    ("TIMER1_CAPT", 14),
    ("TIMER1_COMPA", 15),
    ("TIMER1_COMPB", 16),
    ("TIMER1_COMPC", 17),
    ("TIMER1_OVF", 18),
    ("TIMER0_COMPA", 19),
    ("TIMER0_COMPB", 20),
    ("TIMER0_OVF", 21),
    ("SPI_STC", 22),
    ("USART1_RX", 23),
    ("USART1_UDRE", 24),
    ("USART1_TX", 25),
    ("ANALOG_COMP", 26),
    ("EE_READY", 27),
    ("SPM_READY", 28),
];

/// `ATmega1284P` interrupt vectors.
static ATMEGA1284P_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("INT2", 3),
    ("PCINT0", 4),
    ("PCINT1", 5),
    ("PCINT2", 6),
    ("PCINT3", 7),
    ("WDT", 8),
    ("TIMER2_COMPA", 9),
    ("TIMER2_COMPB", 10),
    ("TIMER2_OVF", 11),
    ("TIMER1_CAPT", 12),
    ("TIMER1_COMPA", 13),
    ("TIMER1_COMPB", 14),
    ("TIMER1_OVF", 15),
    ("TIMER0_COMPA", 16),
    ("TIMER0_COMPB", 17),
    ("TIMER0_OVF", 18),
    ("SPI_STC", 19),
    ("USART0_RX", 20),
    ("USART0_UDRE", 21),
    ("USART0_TX", 22),
    ("ANALOG_COMP", 23),
    ("ADC", 24),
    ("EE_READY", 25),
    ("TWI", 26),
    ("SPM_READY", 27),
    ("USART1_RX", 28),
    ("USART1_UDRE", 29),
    ("USART1_TX", 30),
    ("TIMER3_CAPT", 31),
    ("TIMER3_COMPA", 32),
    ("TIMER3_COMPB", 33),
    ("TIMER3_OVF", 34),
];

/// `ATtiny85` interrupt vectors.
static ATTINY85_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("PCINT0", 2),
    ("TIMER1_COMPA", 3),
    ("TIMER1_OVF", 4),
    ("TIMER0_OVF", 5),
    ("EE_READY", 6),
    ("ANALOG_COMP", 7),
    ("ADC", 8),
    ("TIMER1_COMPB", 9),
    ("TIMER0_COMPA", 10),
    ("TIMER0_COMPB", 11),
    ("WDT", 12),
    ("USI_START", 13),
    ("USI_OVF", 14),
];

/// `ATtiny84` interrupt vectors.
static ATTINY84_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("PCINT0", 2),
    ("PCINT1", 3),
    ("WDT", 4),
    ("TIMER1_CAPT", 5),
    ("TIMER1_COMPA", 6),
    ("TIMER1_COMPB", 7),
    ("TIMER1_OVF", 8),
    ("TIMER0_COMPA", 9),
    ("TIMER0_COMPB", 10),
    ("TIMER0_OVF", 11),
    ("ANALOG_COMP", 12),
    ("ADC", 13),
    ("EE_READY", 14),
    ("USI_START", 15),
    ("USI_OVF", 16),
];

/// `ATtiny88` interrupt vectors.
static ATTINY88_VECTORS: &[(&str, u8)] = &[
    ("INT0", 1),
    ("INT1", 2),
    ("PCINT0", 3),
    ("PCINT1", 4),
    ("PCINT2", 5),
    ("PCINT3", 6),
    ("WDT", 7),
    ("TIMER1_CAPT", 8),
    ("TIMER1_COMPA", 9),
    ("TIMER1_COMPB", 10),
    ("TIMER1_OVF", 11),
    ("TIMER0_COMPA", 12),
    ("TIMER0_COMPB", 13),
    ("TIMER0_OVF", 14),
    ("SPI_STC", 15),
    ("ADC", 16),
    ("EE_READY", 17),
    ("ANALOG_COMP", 18),
    ("TWI", 19),
];

/// Looks up an interrupt vector number by name.
pub fn lookup(mcu: Mcu, name: &str) -> Option<u8> {
    mcu.table()
        .iter()
        .find(|(vector_name, _)| *vector_name == name)
        .map(|(_, number)| *number)
}

/// Returns the MCU selected through the macro crate's Cargo features.
///
/// The `una` crate forwards its `atmega328p`, `atmega32u4` and `atmega2560`
/// features, so the macro crate always sees exactly the feature set of the
/// firmware.
pub const fn selected_mcu() -> Result<Mcu, &'static str> {
    let enabled = [
        cfg!(feature = "atmega328p"),
        cfg!(feature = "atmega328pb"),
        cfg!(feature = "atmega32u4"),
        cfg!(feature = "atmega16u4"),
        cfg!(feature = "atmega2560"),
        cfg!(feature = "atmega32u2"),
        cfg!(feature = "atmega1284p"),
        cfg!(feature = "attiny85"),
        cfg!(feature = "attiny84"),
        cfg!(feature = "attiny88"),
    ];
    let mcus = [
        Mcu::Atmega328p,
        Mcu::Atmega328pb,
        Mcu::Atmega32u4,
        Mcu::Atmega16u4,
        Mcu::Atmega2560,
        Mcu::Atmega32u2,
        Mcu::Atmega1284p,
        Mcu::Attiny85,
        Mcu::Attiny84,
        Mcu::Attiny88,
    ];

    let mut found = None;
    let mut count = 0;
    let mut index = 0;

    while index < enabled.len() {
        if enabled[index] {
            if count == 0 {
                found = Some(mcus[index]);
            }

            count += 1;
        }

        index += 1;
    }

    match (count, found) {
        (1, Some(mcu)) => Ok(mcu),
        (0, _) => Err("no MCU is selected; `#[irq]` needs exactly one MCU feature"),
        _ => Err("more than one MCU feature is selected; `#[irq]` needs exactly one"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Mcu, lookup};

    #[test]
    fn finds_vectors_on_every_mcu() {
        assert_eq!(lookup(Mcu::Atmega328p, "TIMER0_COMPA"), Some(14));
        assert_eq!(lookup(Mcu::Atmega328p, "SPM_READY"), Some(25));
        assert_eq!(lookup(Mcu::Atmega32u4, "TIMER0_COMPA"), Some(21));
        assert_eq!(lookup(Mcu::Atmega32u4, "USART1_RX"), Some(25));
        assert_eq!(lookup(Mcu::Atmega32u4, "TIMER4_FPF"), Some(42));
        assert_eq!(lookup(Mcu::Atmega2560, "TIMER0_COMPA"), Some(21));
        assert_eq!(lookup(Mcu::Atmega2560, "USART3_TX"), Some(56));
        assert_eq!(lookup(Mcu::Atmega328pb, "USART1_TX"), Some(30));
        assert_eq!(lookup(Mcu::Atmega16u4, "TIMER0_COMPA"), Some(21));
        assert_eq!(lookup(Mcu::Atmega32u2, "USART1_RX"), Some(23));
        assert_eq!(lookup(Mcu::Atmega1284p, "TIMER3_OVF"), Some(34));
        assert_eq!(lookup(Mcu::Attiny85, "TIMER0_COMPA"), Some(10));
        assert_eq!(lookup(Mcu::Attiny84, "TIMER1_COMPA"), Some(6));
        assert_eq!(lookup(Mcu::Attiny88, "TWI"), Some(19));
    }

    #[test]
    fn rejects_unknown_and_cross_mcu_names() {
        assert_eq!(lookup(Mcu::Atmega328p, "NOPE"), None);
        assert_eq!(lookup(Mcu::Atmega328p, "USART0_RX"), None);
        assert_eq!(lookup(Mcu::Atmega32u4, "USART0_RX"), None);
        assert_eq!(lookup(Mcu::Atmega32u4, "TIMER2_COMPA"), None);
        assert_eq!(lookup(Mcu::Atmega2560, "USART_RX"), None);
    }
}
