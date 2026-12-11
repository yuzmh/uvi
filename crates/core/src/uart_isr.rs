//! USART interrupt entry points.
//!
//! One receive handler and one data-register-empty handler are emitted per
//! USART instance. They live in their own module so the vector code is only
//! linked when the buffered driver is used.

/// Defines the two interrupt handlers of one USART instance.
macro_rules! uart_isrs {
    ($rx_fn:ident, $tx_fn:ident, $keep_rx:ident, $keep_tx:ident, $rx:literal, $tx:literal, $id:literal, $base:literal) => {
        #[unsafe(export_name = $rx)]
        extern "avr-interrupt" fn $rx_fn() {
            crate::uart::rx_isr($id, $base);
        }

        #[unsafe(export_name = $tx)]
        extern "avr-interrupt" fn $tx_fn() {
            crate::uart::tx_isr($id, $base);
        }

        #[used]
        static $keep_rx: extern "avr-interrupt" fn() = $rx_fn;

        #[used]
        static $keep_tx: extern "avr-interrupt" fn() = $tx_fn;
    };
}

#[cfg(feature = "atmega328p")]
uart_isrs!(
    usart0_rx,
    usart0_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_18",
    "__vector_19",
    0,
    0xC0
);

#[cfg(feature = "atmega328pb")]
uart_isrs!(
    usart0_rx,
    usart0_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_18",
    "__vector_19",
    0,
    0xC0
);

#[cfg(feature = "atmega328pb")]
uart_isrs!(
    usart1_rx,
    usart1_udre,
    KEEP_1_RX,
    KEEP_1_TX,
    "__vector_28",
    "__vector_29",
    1,
    0xC8
);

#[cfg(feature = "atmega2560")]
uart_isrs!(
    usart0_rx,
    usart0_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_25",
    "__vector_26",
    0,
    0xC0
);

#[cfg(feature = "atmega2560")]
uart_isrs!(
    usart1_rx,
    usart1_udre,
    KEEP_1_RX,
    KEEP_1_TX,
    "__vector_36",
    "__vector_37",
    1,
    0xC8
);

#[cfg(feature = "atmega2560")]
uart_isrs!(
    usart2_rx,
    usart2_udre,
    KEEP_2_RX,
    KEEP_2_TX,
    "__vector_51",
    "__vector_52",
    2,
    0xD0
);

#[cfg(feature = "atmega2560")]
uart_isrs!(
    usart3_rx,
    usart3_udre,
    KEEP_3_RX,
    KEEP_3_TX,
    "__vector_54",
    "__vector_55",
    3,
    0xD8
);

#[cfg(any(feature = "atmega32u4", feature = "atmega16u4"))]
uart_isrs!(
    usart1_rx,
    usart1_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_25",
    "__vector_26",
    0,
    0xC8
);

#[cfg(feature = "atmega32u2")]
uart_isrs!(
    usart1_rx,
    usart1_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_23",
    "__vector_24",
    0,
    0xC8
);

#[cfg(feature = "atmega1284p")]
uart_isrs!(
    usart0_rx,
    usart0_udre,
    KEEP_0_RX,
    KEEP_0_TX,
    "__vector_20",
    "__vector_21",
    0,
    0xC0
);

#[cfg(feature = "atmega1284p")]
uart_isrs!(
    usart1_rx,
    usart1_udre,
    KEEP_1_RX,
    KEEP_1_TX,
    "__vector_28",
    "__vector_29",
    1,
    0xC8
);
