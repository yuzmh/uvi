# GPIO

## Synopsis

```rust
use uvi::{Mode, Pin, Result};

let mut pin = Pin::new(13, Mode::Output)?;
pin.high();
pin.toggle();
let level = pin.read();
```

Constant pin numbers can be checked at compile time:

```rust
use uvi::{Mode, pin};

let led = pin!(13, Mode::Output);
```

## Description

`Pin` is a move-only handle to one board pin. It records its mode. With the
optional `pin-ownership` feature, `uvi-core` also records the claim in a bitmap;
dropping the handle releases it. Without the feature, `Pin` is still move-only,
but two handles can address the same pad if firmware constructs them twice.

The high-level driver is in `uvi-core::gpio`; raw register operations are in
`uvi-hal::gpio`. The facade re-exports `Pin` and `Mode`.

## Pin numbering

Pin numbers are board pin numbers where the part has a standard board, and
port-based numbers otherwise. The selected MCU defines the valid range;
`Pin::is_valid`, `pin!`, and `pins!` check it at compile time. A number that is
absent from the map is rejected even when it lies between two valid numbers.

- **ATmega328P, ATmega328PB** — Arduino Uno numbering, 0..=19. Pins 14..=19 are
  A0..=A5. On the ATmega328PB, USART1 uses TX = 11 (PB3) and RX = 12 (PB4). Only
  the primary SPI and TWI instances are exposed; the second instances exist in
  hardware but are not mapped.
- **ATmega2560** — Arduino Mega 2560 numbering, 0..=69.
- **ATmega32U4, ATmega16U4** — Arduino Leonardo numbering, 0..=23.
- **ATmega32U2** — port-based: PB0..=PB7 = 0..=7, PC0..=PC7 = 8..=15,
  PD0..=PD7 = 16..=23.
- **ATmega1284P** — port-based: PA0..=PA7 = 0..=7, PB0..=PB7 = 8..=15,
  PC0..=PC7 = 16..=23, PD0..=PD7 = 24..=31.
- **ATtiny85** — PB0..=PB5 = 0..=5.
- **ATtiny84** — PA0..=PA7 = 0..=7, PB0..=PB3 = 8..=11.
- **ATtiny88** — PA0..=PA3 = 0..=3, PB0..=PB7 = 8..=15, PC0..=PC7 = 16..=23,
  PD0..=PD7 = 24..=31.

The ATtiny88 therefore has no pins 4..=7.

## Types

### `Mode`

| Variant                 | Meaning                                                     |
| ----------------------- | ----------------------------------------------------------- |
| `Input`                 | High-impedance digital input.                               |
| `Output`                | Push-pull output, configured low.                           |
| `InputPullup`           | Input with the internal pull-up.                            |
| `InputPulldown`         | Input with an internal pull-down; unsupported on AVR.       |
| `Analog`                | Input with the digital buffer disabled on ADC-capable pins. |
| `OutputOpenDrain`       | Released high or driven low.                                |
| `OutputOpenDrainPullup` | Released high through the pull-up or driven low.            |

`Mode` is `Copy`, `Clone`, `Debug`, `Eq`, and `PartialEq`.

### `Pin`

`Pin` is not `Copy` and not `Clone`. It stores a hardware handle, the board pin
number, and the last applied mode.

## Methods

| Method                                            | Description                                 |
| ------------------------------------------------- | ------------------------------------------- |
| `Pin::new(number: u8, mode: Mode) -> Result<Pin>` | Claims a pin and applies a mode.            |
| `Pin::is_valid(number: u8) -> bool`               | Compile-time-capable board pin check.       |
| `high()`                                          | Drives high, or releases an open-drain pin. |
| `low()`                                           | Drives low.                                 |
| `write(high: bool)`                               | Calls `high` or `low`.                      |
| `toggle()`                                        | Inverts the pin.                            |
| `read() -> bool`                                  | Reads the pin level.                        |
| `mode(mode: Mode) -> Result<()>`                  | Changes the mode.                           |
| `get_mode() -> Mode`                              | Returns the cached mode.                    |
| `number() -> u8`                                  | Returns the board pin number.               |

## Errors

`Pin::new` returns:

- `Error::InvalidPin` for an unknown board pin;
- `Error::PinInUse` if the pin is already owned and `pin-ownership` is enabled;
- `Error::UnsupportedMode` if the mode is unavailable.

`Pin::mode` returns `Error::UnsupportedMode` and leaves the previous mode
active. With `pin-ownership`, `Pin::new` releases the temporary claim when
construction fails.

## Pin macro

```rust
use uvi::{Mode, pin};

let led = pin!(13, Mode::Output);
```

The number must be a constant expression. An invalid number is a compile error.
The macro expands to `StaticPin::<N>::claim`; with `pin-ownership` enabled it
also panics if the pin is already owned at run time. Use `StaticPin::claim` or
`Pin::new` when a fallible path is required.

Multiple pins can be claimed at once with `pins!`. The result is a tuple because
each pin has its own type:

```rust
use uvi::{Mode, pins};

let (led, button) = pins![
    (13, Mode::Output),
    (2, Mode::InputPullup),
];
```

## Pin maps

### ATmega328P

| Board pins | Port              |
| ---------- | ----------------- |
| 0..7       | PD0..PD7          |
| 8..13      | PB0..PB5          |
| 14..19     | PC0..PC5 (A0..A5) |

### ATmega328PB

The pin map is identical to the ATmega328P. USART1 uses pin 11 (PB3) for TX and
pin 12 (PB4) for RX.

### ATmega2560

| Board pins | Port               |
| ---------- | ------------------ |
| 0, 1       | PE0, PE1           |
| 2, 3, 5    | PE4, PE5, PE3      |
| 4          | PG5                |
| 6..9       | PH3..PH6           |
| 10..13     | PB4..PB7           |
| 14..17     | PJ1, PJ0, PH1, PH0 |
| 18..21     | PD3..PD0           |
| 22..29     | PA0..PA7           |
| 30..37     | PC7..PC0           |
| 38         | PD7                |
| 39..41     | PG2..PG0           |
| 42..49     | PL7..PL0           |
| 50..53     | PB3..PB0           |
| 54..61     | PF0..PF7 (A0..A7)  |
| 62..69     | PK0..PK7 (A8..A15) |

### ATmega32U4

| Board pins | Port                                     |
| ---------- | ---------------------------------------- |
| 0, 1       | PD2, PD3                                 |
| 2, 3       | PD1, PD0                                 |
| 4          | PD4                                      |
| 5          | PC6                                      |
| 6          | PD7                                      |
| 7          | PE6                                      |
| 8..11      | PB4..PB7                                 |
| 12         | PD6                                      |
| 13         | PC7                                      |
| 14..17     | PB3, PB1, PB2, PB0 (MISO, SCK, MOSI, SS) |
| 18..23     | PF7..PF4, PF1, PF0 (A0..A5)              |

### ATmega16U4

The pin map is identical to the ATmega32U4. The ATmega16U4 has 16 KiB of flash
rather than 32 KiB.

### ATmega32U2

| Board pins | Port     |
| ---------- | -------- |
| 0..7       | PB0..PB7 |
| 8..15      | PC0..PC7 |
| 16..23     | PD0..PD7 |

### ATmega1284P

| Board pins | Port     |
| ---------- | -------- |
| 0..7       | PA0..PA7 |
| 8..15      | PB0..PB7 |
| 16..23     | PC0..PC7 |
| 24..31     | PD0..PD7 |

### ATtiny85

| Board pins | Port     |
| ---------- | -------- |
| 0..5       | PB0..PB5 |

### ATtiny84

| Board pins | Port     |
| ---------- | -------- |
| 0..7       | PA0..PA7 |
| 8..11      | PB0..PB3 |

### ATtiny88

| Board pins | Port     |
| ---------- | -------- |
| 0..3       | PA0..PA3 |
| 8..15      | PB0..PB7 |
| 16..23     | PC0..PC7 |
| 24..31     | PD0..PD7 |

## Modes in detail

### Input and pull-up

`Input` sets `DDR = 0` and `PORT = 0`. `InputPullup` sets `DDR = 0` and
`PORT = 1`. AVR has no internal pull-down; `InputPulldown` returns
`Error::UnsupportedMode`.

### Output

`Output` sets `DDR = 1` and starts low. `high` and `low` update the port latch.
Updates use a short critical section so an interrupt cannot lose unrelated bits
on the same port.

### Analog

`Analog` configures an input and disables the digital input buffer when the
`adc` feature is enabled and the pin has an ADC channel. On AVR this is done
through the `DIDR` registers. Calling `high`, `low`, or `toggle` while in analog
mode is not meaningful; select a digital mode first.

### Open-drain

AVR has no dedicated open-drain driver. The HAL switches between output-low and
high-impedance:

- released high: `DDR = 0`, `PORT = 0`;
- released high with pull-up: `DDR = 0`, `PORT = 1`;
- driven low: `DDR = 1`, `PORT = 0`.

`toggle` switches between released and driven-low by reading the direction bit.

## Typed pins

`InputPin` and `OutputPin` encode the direction in the type. They prevent
driving an input or reading a pin whose direction was changed by mistake:

```rust
use uvi::{InputPin, OutputPin, pin};

let mut led = OutputPin::new(pin!(13, uvi::Mode::Output));
let button = InputPin::pullup(pin!(2, uvi::Mode::InputPullup))?;

led.high();
led.low();
if button.is_low() {
    // pressed
}
```

`InputPin::new` creates a floating input, `InputPin::pullup` enables the
internal pull-up, and `OutputPin::new` configures a push-pull output driven low.
The backend is preserved: `OutputPin<StaticPin<13>>` keeps the single
`sbi`/`cbi` write path, while `OutputPin` uses the runtime `Pin` path. If you
need to name the type, write `OutputPin<StaticPin<13>>` or
`InputPin<StaticPin<2>>`. Use
`InputPin::into_pin` or `OutputPin::into_pin` to return the backend, or
`InputPin::into_output` / `OutputPin::into_input` to switch direction explicitly.
Drivers accept the typed pins through `impl Into<Pin>`.

## Compile-time pins

`pin!` returns a `StaticPin<N>` that carries the board number in its type. On
ports that live in the AVR I/O space, `high()` and `low()` compile to a single
`sbi`/`cbi` instruction with no critical section:

```rust
use uvi::{Mode, pin};

let mut led = pin!(13, Mode::Output);
led.high();
led.low();
led.toggle();
```

The fallible form is `StaticPin::<13>::claim(Mode::Output)?` when the pin may
already be owned. On extended ports (for example `PORTH` on the ATmega2560), the
normal pin path is used. `StaticPin` follows the same ownership rules when
`pin-ownership` is enabled and can be converted back with `into_pin()`.

On I/O-space ports, `toggle()` also uses `sbic` plus `sbi`/`cbi` instead of the
runtime read-modify-write path.

## Ownership

```rust
uart_buffers!(UART0_BUFFERS, 16);
let uart = Uart::new(0, tx, rx, 115_200.baud(), &UART0_BUFFERS)?;
```

Drivers take pins by value, so a pin stays with the driver until it is dropped.

The `pin-ownership` feature is opt-in. It adds the ownership bitmap, the `Drop`
implementation, and the `PinInUse` check, so a second `Pin::new` for the same
number fails instead of silently aliasing. This is useful when a driver and a
raw `Pin` may address the same pad. Leave it disabled when pins are never
claimed twice and the bitmap, critical section, and `Drop` overhead are not
wanted.

## Escape hatch

The selected PAC is re-exported as `uvi::pac`:

```rust
let port = unsafe { &*uvi::pac::PORTB::ptr() };
let value = port.portb().read().bits();
```

Direct register access is unsafe and bypasses the optional pin-ownership
registry.

`Pin::write_unchecked` is the same escape hatch for a single pin. It skips the
critical section and does not change the pin mode, so configure it as an output
first. The caller must guarantee that no interrupt writes to the same port:

```rust
unsafe { led.write_unchecked(true) };
```

## Example

```rust
use uvi::{Mode, Result, pin};

fn blink_once() -> Result<()> {
    let mut led = pin!(13, Mode::Output);
    led.high();
    led.low();
    Ok(())
}
```

## See also

- [Concepts](concepts.md)
- [ADC](adc.md)
- [Errors](errors.md)
