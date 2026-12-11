# SPI

## Synopsis

```rust
use una::{Mode, Pin, Spi, SpiMode, SpiPins, Units};

let pins = SpiPins {
    sck: Pin::new(13, Mode::Input)?,
    miso: Pin::new(12, Mode::Input)?,
    mosi: Pin::new(11, Mode::Input)?,
    cs: Pin::new(10, Mode::Input)?,
};

let mut spi = Spi::new(0, pins, 4.mhz())?;
spi.select(true);
let value = spi.transfer(0x42);
spi.select(false);
```

## Description

`Spi` is a blocking SPI master. It is MSB-first and supports clock modes 0
through 3. Chip select is owned by the driver and driven manually.

## Types

### `SpiPins`

| Field  | Meaning                       |
| ------ | ----------------------------- |
| `sck`  | Serial clock output           |
| `miso` | Master-in slave-out input     |
| `mosi` | Master-out slave-in output    |
| `cs`   | Active-low chip select output |

### `SpiMode`

| Variant | CPOL | CPHA |
| ------- | ---- | ---- |
| `Mode0` | 0    | 0    |
| `Mode1` | 0    | 1    |
| `Mode2` | 1    | 0    |
| `Mode3` | 1    | 1    |

## Methods

| Method                                    | Description                                     |
| ----------------------------------------- | ----------------------------------------------- |
| `Spi::new(id, pins, freq) -> Result<Spi>` | Configures the bus.                             |
| `freq(Frequency) -> Result<()>`           | Changes the clock.                              |
| `get_freq() -> Frequency`                 | Returns the actual clock.                       |
| `mode(SpiMode)`                           | Changes CPOL/CPHA.                              |
| `get_mode() -> SpiMode`                   | Returns the current mode.                       |
| `select(bool)`                            | Drives CS low (true) or high (false).           |
| `read() -> u8`                            | Transfers `0xFF` and returns the received byte. |
| `write(u8)`                               | Sends a byte and discards the response.         |
| `transfer(u8) -> u8`                      | Full-duplex byte exchange.                      |

## Pin maps

| Device                 | SCK | MISO | MOSI | CS  |
| ---------------------- | --- | ---- | ---- | --- |
| ATmega328P             | 13  | 12   | 11   | 10  |
| ATmega328PB            | 13  | 12   | 11   | 10  |
| ATmega2560             | 52  | 50   | 51   | 53  |
| ATmega32U4, ATmega16U4 | 15  | 14   | 16   | 17  |
| ATmega32U2, ATmega16U2 | 15  | 14   | 13   | 12  |
| ATmega1284P            | 15  | 14   | 13   | 12  |
| ATtiny88               | 13  | 12   | 11   | 10  |

Only id `0` is available. Other ids and mismatched pins return
`Error::InvalidArgument`. The ATmega328PB has a second SPI instance in hardware,
but it is not mapped; only the primary instance is exposed. The ATtiny85 and
ATtiny84 have no SPI peripheral and do not provide the `spi` feature.

## Clock

The available divisors are 2, 4, 8, 16, 32, 64, and 128 relative to the CPU
clock. `Spi::new` and `freq` choose the fastest divisor that does not exceed the
request. Zero and rates below `CPU_HZ / 128` return `Error::InvalidFrequency`.

`get_freq` returns the actual hardware frequency, not the requested value.

## Chip select

`Spi::new` configures CS as an output and drives it high before enabling the
other outputs. `select(true)` drives it low. `Drop` disables SPI and drives CS
high. The selected slave must be asserted before `transfer` and released after
the transaction.

## Example

```rust
use una::{Mode, Pin, Spi, SpiPins, Units};

fn read_register() -> una::Result<u8> {
    let pins = SpiPins {
        sck: Pin::new(13, Mode::Input)?,
        miso: Pin::new(12, Mode::Input)?,
        mosi: Pin::new(11, Mode::Input)?,
        cs: Pin::new(10, Mode::Input)?,
    };

    let mut spi = Spi::new(0, pins, 1.mhz())?;
    spi.select(true);
    spi.write(0x80);
    let value = spi.read();
    spi.select(false);

    Ok(value)
}
```

## Notes

- Master mode only.
- Blocking transfers; no interrupt or DMA path.
- Clock changes must not race an active transfer.
- SPI signal integrity depends on wiring, supply, and slave timing.

## See also

- [UART](uart.md)
- [I2C](i2c.md)
- [Errors](errors.md)
