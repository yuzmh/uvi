# UART

## Synopsis

```rust
use una::{Mode, Pin, Units, Uart};

let tx = Pin::new(1, Mode::Input)?;
let rx = Pin::new(0, Mode::Input)?;
let mut uart = Uart::new(0, (tx, rx), 115_200.baud())?;

uart.write_all(b"hello\r\n")?;
let byte = uart.read()?;
```

## Description

`Uart` is a blocking 8N1 asynchronous serial driver. It owns its TX and RX pins,
enables the transmitter and receiver, and uses the normal-speed divisor mode.

No receive buffer or interrupt handler is created. `read` blocks until a byte is
available; `try_read` returns `Error::WouldBlock` when the receiver is empty.

## Types

```rust
pub struct Uart { /* private */ }
```

## Methods

| Method | Description |
| --- | --- |
| `Uart::new(id, (tx, rx), baud) -> Result<Uart>` | Configures a USART. |
| `baud(Baud) -> Result<()>` | Changes the divisor. |
| `get_baud() -> Baud` | Returns the configured request. |
| `available() -> bool` | True when a byte is waiting. |
| `read() -> Result<u8>` | Blocks until a byte arrives. |
| `try_read() -> Result<u8>` | Non-blocking read. |
| `write(u8) -> Result<()>` | Blocks until the data register is empty. |
| `write_all(&[u8]) -> Result<()>` | Writes every byte. |
| `flush()` | Waits for the last frame and clears TXC. |

## UART instances and pins

| Device | Id | TX | RX |
| --- | --- | --- | --- |
| ATmega328P | 0 | 1 | 0 |
| ATmega2560 | 0 | 1 | 0 |
| ATmega2560 | 1 | 18 | 19 |
| ATmega2560 | 2 | 16 | 17 |
| ATmega2560 | 3 | 14 | 15 |
| ATmega32U4 | 0 | 1 | 0 |

The pin pair must match the selected id. Unknown ids or mismatched pins return
`Error::InvalidArgument`.

## Baud rate

`U2X` is always zero. The divisor is:

```text
UBRR = CPU_HZ / (16 * baud) - 1
```

The result must fit the 12-bit `UBRR` register. Zero, unrepresentable rates, and
rates that produce an out-of-range divisor return `Error::InvalidBaud`. The
actual rate can differ slightly from the requested rate.

## Receive errors

A received byte can report:

| Error | Hardware condition |
| --- | --- |
| `Error::Overrun` | Data register was overwritten before it was read. |
| `Error::Framing` | Invalid stop bit. |
| `Error::Parity` | Invalid parity bit. |

The corrupted byte is discarded when an error is returned.

## Example

```rust
use una::{Mode, Pin, Units, Uart};

fn open_serial() -> una::Result<Uart> {
    let tx = Pin::new(1, Mode::Input)?;
    let rx = Pin::new(0, Mode::Input)?;
    Uart::new(0, (tx, rx), 9_600.baud())
}
```

## Notes

- Operations are blocking and not interrupt-driven.
- Do not change the baud rate while a frame is in flight.
- `Drop` disables the transmitter and receiver.
- External line drivers or level shifting must match the AVR supply.

## See also

- [SPI](spi.md)
- [I2C](i2c.md)
- [Errors](errors.md)
