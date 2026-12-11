# Serial buses

## UART

```rust
use una::{Mode, Pin, Units, Uart};

let tx = Pin::new(1, Mode::Input)?;
let rx = Pin::new(0, Mode::Input)?;
let mut uart = Uart::new(0, (tx, rx), 115_200.baud())?;

uart.write_all(b"hello\r\n")?;
let byte = uart.read()?;
uart.flush();
```

The driver configures 8N1, enables TX and RX, and uses the normal-speed divisor.
All operations are blocking. No interrupt-driven receive buffer is provided.

Supported UARTs:

| Device | Ids | Pins `(tx, rx)` |
| --- | --- | --- |
| ATmega328P | 0 | (1, 0) |
| ATmega2560 | 0 | (1, 0) |
| ATmega2560 | 1 | (18, 19) |
| ATmega2560 | 2 | (16, 17) |
| ATmega2560 | 3 | (14, 15) |

Methods: `new`, `baud`, `get_baud`, `read`, `try_read`, `write`, `write_all`,
`flush`, `available`.

Receive errors map to `Error::Overrun`, `Error::Framing`, and `Error::Parity`.

## SPI

```rust
use una::{Mode, Pin, Spi, SpiMode, SpiPins, Units};

let pins = SpiPins {
    sck: Pin::new(13, Mode::Input)?,
    miso: Pin::new(12, Mode::Input)?,
    mosi: Pin::new(11, Mode::Input)?,
    cs: Pin::new(10, Mode::Input)?,
};

let mut spi = Spi::new(0, pins, 4.mhz())?;
spi.mode(SpiMode::Mode0);
spi.select(true);
let received = spi.transfer(0x42);
spi.select(false);
```

The SPI driver is master-only, MSB-first, and blocking. Modes 0 through 3 are
supported. `select(true)` drives chip select low.

| Device | SCK | MISO | MOSI | CS |
| --- | --- | --- | --- | --- |
| ATmega328P | 13 | 12 | 11 | 10 |
| ATmega2560 | 52 | 50 | 51 | 53 |

## I2C

```rust
use una::{Mode, Pin, I2c, Units};

let sda = Pin::new(18, Mode::Input)?;
let scl = Pin::new(19, Mode::Input)?;
let mut i2c = I2c::new(0, (sda, scl), 100.khz())?;

let mut buffer = [0u8; 4];
i2c.write_read(0x50, &[0x00], &mut buffer)?;
```

The TWI driver is a blocking 7-bit master. It supports `write`, `read`, and
`write_read` (repeated START). The SCL frequency is limited to 400 kHz.

| Device | SDA | SCL |
| --- | --- | --- |
| ATmega328P | 18 | 19 |
| ATmega2560 | 20 | 21 |

External pull-up resistors are required. Status waits are bounded and return
`Error::Timeout` instead of hanging.
