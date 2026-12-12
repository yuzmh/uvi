//! Compile-time checked pin and peripheral constructor macros.

/// Returns `true` when a pin has an ADC channel.
#[cfg(feature = "adc")]
#[must_use]
pub const fn valid_adc(number: u8) -> bool {
    uvi_hal::adc::map(number).is_some()
}

/// Returns `true` when a pin has a PWM channel.
#[cfg(feature = "pwm")]
#[must_use]
pub const fn valid_pwm(number: u8) -> bool {
    uvi_hal::pwm::map(number).is_some()
}

/// Returns `true` when a UART id exists.
#[cfg(feature = "uart")]
#[must_use]
pub const fn valid_uart(id: u8) -> bool {
    uvi_hal::uart::pins(id).is_some()
}

/// Returns `(tx, rx)` for a UART id.
#[cfg(feature = "uart")]
#[must_use]
pub const fn uart_pins(id: u8) -> (u8, u8) {
    match uvi_hal::uart::pins(id) {
        Some(pins) => pins,
        None => (0, 0),
    }
}

/// Returns `(sck, miso, mosi, cs)` for the SPI bus.
#[cfg(feature = "spi")]
#[must_use]
pub const fn spi_pins() -> (u8, u8, u8, u8) {
    uvi_hal::spi::pins()
}

/// Returns `(sda, scl)` for the I2C bus.
#[cfg(feature = "i2c")]
#[must_use]
pub const fn i2c_pins() -> (u8, u8) {
    uvi_hal::i2c::pins()
}

/// Creates an [`Adc`](crate::adc::Adc) with a compile-time checked analog pin.
#[cfg(feature = "adc")]
#[macro_export]
macro_rules! adc {
    ($pin:expr) => {{
        const _: () = assert!(
            $crate::pins::valid_adc($pin),
            "uvi: pin has no ADC channel on the selected MCU"
        );

        let pin = $crate::pin!($pin, $crate::gpio::Mode::Analog);

        match $crate::adc::Adc::new(pin) {
            ::core::result::Result::Ok(adc) => adc,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}

/// Creates a [`Pwm`](crate::pwm::Pwm) with a compile-time checked PWM pin.
#[cfg(feature = "pwm")]
#[macro_export]
macro_rules! pwm {
    ($pin:expr, $freq:expr) => {{
        const _: () = assert!(
            $crate::pins::valid_pwm($pin),
            "uvi: pin has no PWM channel on the selected MCU"
        );

        let pin = $crate::pin!($pin, $crate::gpio::Mode::Input);

        match $crate::pwm::Pwm::new(pin, $freq) {
            ::core::result::Result::Ok(pwm) => pwm,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}

/// Creates a [`Uart`](crate::uart::Uart), claims its standard pins, and uses
/// the supplied [buffers](crate::uart::UartBuffers).
#[cfg(feature = "uart")]
#[macro_export]
macro_rules! uart {
    ($id:expr, $baud:expr, $buffers:expr) => {{
        const _: () = assert!(
            $crate::pins::valid_uart($id),
            "uvi: UART id does not exist on the selected MCU"
        );

        const PINS: (u8, u8) = $crate::pins::uart_pins($id);
        let tx = $crate::pin!(PINS.0, $crate::gpio::Mode::Input);
        let rx = $crate::pin!(PINS.1, $crate::gpio::Mode::Input);

        match $crate::uart::Uart::new($id, tx, rx, $baud, $buffers) {
            ::core::result::Result::Ok(uart) => uart,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}

/// Creates an [`Spi`](crate::spi::Spi) and claims its standard pins.
#[cfg(feature = "spi")]
#[macro_export]
macro_rules! spi {
    ($freq:expr) => {{
        const PINS: (u8, u8, u8, u8) = $crate::pins::spi_pins();
        let (sck, miso, mosi, cs) = $crate::pins![
            (PINS.0, $crate::gpio::Mode::Input),
            (PINS.1, $crate::gpio::Mode::Input),
            (PINS.2, $crate::gpio::Mode::Input),
            (PINS.3, $crate::gpio::Mode::Input),
        ];

        match $crate::spi::Spi::new(sck, miso, mosi, cs, $freq) {
            ::core::result::Result::Ok(spi) => spi,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}

/// Creates an [`I2c`](crate::i2c::I2c) and claims its standard pins.
#[cfg(feature = "i2c")]
#[macro_export]
macro_rules! i2c {
    ($freq:expr) => {{
        const PINS: (u8, u8) = $crate::pins::i2c_pins();
        let sda = $crate::pin!(PINS.0, $crate::gpio::Mode::Input);
        let scl = $crate::pin!(PINS.1, $crate::gpio::Mode::Input);

        match $crate::i2c::I2c::new(sda, scl, $freq) {
            ::core::result::Result::Ok(i2c) => i2c,
            ::core::result::Result::Err(_) => ::core::panic!(),
        }
    }};
}
