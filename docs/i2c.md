# I2C

## Synopsis

```rust
use una::{Mode, Pin, I2c, Units};

let sda = Pin::new(18, Mode::Input)?;
let scl = Pin::new(19, Mode::Input)?;
let mut i2c = I2c::new(0, (sda, scl), 100.khz())?;

let mut buffer = [0u8; 4];
i2c.write_read(0x50, &[0x00], &mut buffer)?;
```

## Description

`I2c` is a blocking 7-bit TWI master. It supports plain writes, plain reads, and
combined write-read transactions with a repeated START.

## Methods

| Method                                                | Description                        |
| ----------------------------------------------------- | ---------------------------------- |
| `I2c::new(id, (sda, scl), freq) -> Result<I2c>`       | Configures the bus.                |
| `freq(Frequency) -> Result<()>`                       | Changes SCL frequency.             |
| `get_freq() -> Frequency`                             | Returns the actual SCL frequency.  |
| `write(address, &[u8]) -> Result<()>`                 | START, address write, data, STOP.  |
| `read(address, &mut [u8]) -> Result<()>`              | START, address read, data, STOP.   |
| `write_read(address, &[u8], &mut [u8]) -> Result<()>` | Write, repeated START, read, STOP. |

## Addressing

Addresses are 7-bit values in `0..=0x7F`. The read/write bit is added by the
driver. Addresses above `0x7F` return `Error::InvalidAddress`.

## Pin maps

| Device                 | SDA | SCL |
| ---------------------- | --- | --- |
| ATmega328P             | 18  | 19  |
| ATmega328PB            | 18  | 19  |
| ATmega2560             | 20  | 21  |
| ATmega32U4, ATmega16U4 | 2   | 3   |
| ATmega1284P            | 16  | 17  |
| ATtiny88               | 20  | 21  |

Only id `0` is available. Mismatched pins return `Error::InvalidArgument`. The
ATmega328PB has a second TWI instance in hardware, but it is not mapped. The
ATmega32U2, ATmega16U2, ATtiny85, and ATtiny84 have no TWI peripheral and do not
provide the `i2c` feature.

## Frequency

The driver selects a prescaler from 1, 4, 16, and 64 and computes `TWBR` from the
CPU clock. The SCL rate is limited to 400 kHz. Zero, out-of-range, or
unreachable frequencies return `Error::InvalidFrequency`.

`get_freq` returns the actual rate after truncation.

## Errors

| Error                   | Cause                                 |
| ----------------------- | ------------------------------------- |
| `Error::InvalidAddress` | Address above `0x7F`.                 |
| `Error::Nack`           | Address or data was not acknowledged. |
| `Error::Busy`           | Arbitration lost or bus error.        |
| `Error::Timeout`        | A bounded status wait expired.        |

A STOP is issued even when a transfer fails, so a NACK does not leave the bus
busy.

## Example

```rust
use una::{Mode, Pin, I2c, Units};

fn read_register(address: u8, register: u8) -> una::Result<u8> {
    let sda = Pin::new(18, Mode::Input)?;
    let scl = Pin::new(19, Mode::Input)?;
    let mut i2c = I2c::new(0, (sda, scl), 100.khz())?;

    let mut value = [0u8; 1];
    i2c.write_read(address, &[register], &mut value)?;
    Ok(value[0])
}
```

## Notes

- External pull-up resistors are required. The AVR internal pull-ups are too
  weak for a reliable bus and are not enabled.
- Operations are blocking; every status wait is bounded.
- The driver is master-only.
- Address-only probes can be performed with an empty write slice.

## See also

- [SPI](spi.md)
- [UART](uart.md)
- [Errors](errors.md)
