# UART

## Synopsis

```rust
use uvi::{Mode, Pin, Units, Uart, uart_buffers};

uart_buffers!(UART0_BUFFERS, 16);

let tx = Pin::new(1, Mode::Input)?;
let rx = Pin::new(0, Mode::Input)?;
let mut uart = Uart::<16>::new(0, tx, rx, 115_200.baud(), &UART0_BUFFERS)?;

uart.write_all(b"hello\r\n")?;
uart.flush();
let byte = uart.read()?;
```

## Description

`Uart` is an interrupt-driven 8N1 asynchronous serial driver. It owns its TX
and RX pins, enables the transmitter and receiver, uses the normal-speed
divisor mode, and enables the receive-complete interrupt immediately.

Received bytes are stored in an `N`-byte ring buffer together with their status
byte. [`Uart::write`](uart.md) queues a byte in the same-sized transmit ring and
returns as soon as the buffer has room; the data-register-empty interrupt
drains it in the background. [`Uart::flush`](uart.md) waits until the last
frame has left the shift register.

The buffer set is supplied by the caller, so an unused USART does not reserve
RAM:

```rust
uart_buffers!(UART0_BUFFERS, 32);
let uart = Uart::<32>::new(0, tx, rx, 115_200.baud(), &UART0_BUFFERS)?;
```

Supported capacities are 8, 16, 32, and 64 bytes. Each declared buffer set uses
roughly `3 * N + 5` bytes of static RAM: receive data, receive status, transmit
data, and the ring indices.

The driver owns the `USART*_RX` and `USART*_UDRE` vectors of the selected
device. Do not bind them with `#[irq]` while a `Uart` instance exists.

## Types

```rust
pub struct Uart<const N: usize = 16> { /* private */ }
pub struct UartBuffers<const N: usize> { /* private */ }

uart_buffers!(NAME, CAPACITY);
```

## Methods

| Method                                                     | Description                                |
| ---------------------------------------------------------- | ------------------------------------------ |
| `Uart::new(id, tx, rx, baud, &BUFFERS) -> Result<Uart<N>>` | Configures a USART and starts reception.   |
| `baud(Baud) -> Result<()>`                                 | Changes the divisor.                       |
| `get_baud() -> Baud`                                       | Returns the configured request.            |
| `capacity() -> usize`                                      | Returns the ring-buffer size.              |
| `available() -> bool`                                      | True when a received byte is waiting.      |
| `read() -> Result<u8>`                                     | Blocks until a buffered byte is available. |
| `try_read() -> Result<u8>`                                 | Non-blocking read.                         |
| `write(u8) -> Result<()>`                                  | Queues a byte, blocking only when full.    |
| `try_write(u8) -> Result<()>`                              | Queues a byte or returns `WouldBlock`.     |
| `write_all(&[u8]) -> Result<()>`                           | Queues every byte.                         |
| `flush()`                                                  | Waits for the buffer and the last frame.   |

## UART instances and pins

| Device                 | Id  | TX  | RX  |
| ---------------------- | --- | --- | --- |
| ATmega328P             | 0   | 1   | 0   |
| ATmega328PB            | 0   | 1   | 0   |
| ATmega328PB            | 1   | 11  | 12  |
| ATmega2560             | 0   | 1   | 0   |
| ATmega2560             | 1   | 18  | 19  |
| ATmega2560             | 2   | 16  | 17  |
| ATmega2560             | 3   | 14  | 15  |
| ATmega32U4, ATmega16U4 | 0   | 1   | 0   |
| ATmega32U2, ATmega16U2 | 0   | 19  | 18  |
| ATmega1284P            | 0   | 25  | 24  |
| ATmega1284P            | 1   | 27  | 26  |

The ATmega32U4, ATmega16U4, ATmega32U2, and ATmega16U2 expose only USART1,
which is addressed as instance 0. On the ATmega328PB, USART1 uses pin 11 (PB3)
for TX and pin 12 (PB4) for RX. The ATtiny85, ATtiny84, and ATtiny88 have no
USART and do not provide the `uart` feature.

The pin pair must match the selected id. Unknown ids or mismatched pins return
`Error::InvalidArgument`. A USART slot and its buffer set can belong to one live
UART at a time; a second claim returns `Error::Conflict`.

## Baud rate

`U2X` is always zero. The divisor is:

```text
UBRR = CPU_HZ / (16 * baud) - 1
```

The result must fit the 12-bit `UBRR` register. Zero, unrepresentable rates, and
rates that produce an out-of-range divisor return `Error::InvalidBaud`. The
actual rate can differ slightly from the requested rate.

## Receive errors

A buffered frame can report:

| Error            | Condition                                             |
| ---------------- | ----------------------------------------------------- |
| `Error::Overrun` | Receive buffer overflow, or data register overwritten |
| `Error::Framing` | Invalid stop bit                                      |
| `Error::Parity`  | Invalid parity bit                                    |

A corrupted frame is discarded when its error is returned. A software buffer
overflow is reported once, on the next read, and does not discard the frames
already buffered.

## Example

```rust
use uvi::{Mode, Pin, Units, Uart, uart_buffers};

uart_buffers!(UART0_BUFFERS, 16);

fn open_serial() -> uvi::Result<Uart<16>> {
    let tx = Pin::new(1, Mode::Input)?;
    let rx = Pin::new(0, Mode::Input)?;
    Uart::new(0, tx, rx, 9_600.baud(), &UART0_BUFFERS)
}

fn pump(uart: &mut Uart<16>) -> uvi::Result<()> {
    if let Ok(byte) = uart.try_read() {
        uart.write(byte)?;
    }

    uart.flush();
    Ok(())
}
```

## Notes

- `write` and `try_write` do not wait for the wire; `flush` does.
- Buffer sizes are chosen at compile time, for example `Uart::<32>`.
- Do not change the baud rate while a frame is in flight.
- `Drop` disables the transmitter, the receiver and both interrupts.
- Global interrupts must be enabled for transmission and reception to make
  progress.
- External line drivers or level shifting must match the AVR supply.

## See also

- [Errors](errors.md)
- [Time](time.md)
- [Units](units.md)
