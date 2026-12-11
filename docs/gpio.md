# GPIO

## Synopsis

```rust
use una::{Mode, Pin, Result};

let mut pin = Pin::new(13, Mode::Output)?;
pin.high();
pin.toggle();
let level = pin.read();
```

Constant pin numbers can be checked at compile time:

```rust
use una::{Mode, pin};

let led = pin!(13, Mode::Output);
```

## Description

`Pin` represents exclusive ownership of one board pin. It is move-only and
records its mode. Dropping the handle releases the pin for reuse.

The high-level driver is in `una-core::gpio`; raw register operations are in
`una-hal::gpio`. The facade re-exports `Pin` and `Mode`.

## Types

### `Mode`

| Variant | Meaning |
| --- | --- |
| `Input` | High-impedance digital input. |
| `Output` | Push-pull output, configured low. |
| `InputPullup` | Input with the internal pull-up. |
| `InputPulldown` | Input with an internal pull-down; unsupported on AVR. |
| `Analog` | Input with the digital buffer disabled on ADC-capable pins. |
| `OutputOpenDrain` | Released high or driven low. |
| `OutputOpenDrainPullup` | Released high through the pull-up or driven low. |

`Mode` is `Copy`, `Clone`, `Debug`, `Eq`, and `PartialEq`.

### `Pin`

`Pin` is not `Copy` and not `Clone`. It stores a hardware handle, the board pin
number, and the last applied mode.

## Methods

| Method | Description |
| --- | --- |
| `Pin::new(number: u8, mode: Mode) -> Result<Pin>` | Claims a pin and applies a mode. |
| `Pin::is_valid(number: u8) -> bool` | Compile-time-capable board pin check. |
| `high()` | Drives high, or releases an open-drain pin. |
| `low()` | Drives low. |
| `write(high: bool)` | Calls `high` or `low`. |
| `toggle()` | Inverts the pin. |
| `read() -> bool` | Reads the pin level. |
| `mode(mode: Mode) -> Result<()>` | Changes the mode. |
| `get_mode() -> Mode` | Returns the cached mode. |
| `number() -> u8` | Returns the board pin number. |

## Errors

`Pin::new` returns:

- `Error::InvalidPin` for an unknown board pin;
- `Error::PinInUse` if the pin is already owned;
- `Error::UnsupportedMode` if the mode is unavailable.

`Pin::mode` returns `Error::UnsupportedMode` and leaves the previous mode
active. `Pin::new` releases the temporary claim when construction fails.

## Pin macro

```rust
use una::{Mode, pin};

let led = pin!(13, Mode::Output);
```

The number must be a constant expression. An invalid number is a compile error.
The macro expands to `Pin::new` and panics only if the pin is already owned at
run time. Use `Pin::new` when a fallible path is required.

Multiple pins can be claimed at once with `pins!`:

```rust
use una::{Mode, pins};

let [led, button] = pins![
    (13, Mode::Output),
    (2, Mode::InputPullup),
];
```

## Board pin maps

### ATmega328P

| Board pins | Port |
| --- | --- |
| 0..7 | PD0..PD7 |
| 8..13 | PB0..PB5 |
| 14..19 | PC0..PC5 (A0..A5) |

### ATmega2560

| Board pins | Port |
| --- | --- |
| 0, 1 | PE0, PE1 |
| 2, 3, 5 | PE4, PE5, PE3 |
| 4 | PG5 |
| 6..9 | PH3..PH6 |
| 10..13 | PB4..PB7 |
| 14..17 | PJ1, PJ0, PH1, PH0 |
| 18..21 | PD3..PD0 |
| 22..29 | PA0..PA7 |
| 30..37 | PC7..PC0 |
| 38 | PD7 |
| 39..41 | PG2..PG0 |
| 42..49 | PL7..PL0 |
| 50..53 | PB3..PB0 |
| 54..61 | PF0..PF7 (A0..A7) |
| 62..69 | PK0..PK7 (A8..A15) |

### ATmega32U4

| Board pins | Port |
| --- | --- |
| 0, 1 | PD2, PD3 |
| 2, 3 | PD1, PD0 |
| 4 | PD4 |
| 5 | PC6 |
| 6 | PD7 |
| 7 | PE6 |
| 8..11 | PB4..PB7 |
| 12 | PD6 |
| 13 | PC7 |
| 14..17 | PB3, PB1, PB2, PB0 (MISO, SCK, MOSI, SS) |
| 18..23 | PF7..PF4, PF1, PF0 (A0..A5) |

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

## Ownership

```rust
let pin = Pin::new(13, Mode::Output)?;
let uart = Uart::new(0, (tx, rx), 115_200.baud())?;
```

Drivers take pins by value, so they remain claimed until the driver is dropped.
A second `Pin::new` for the same number returns `Error::PinInUse`.

## Escape hatch

The selected PAC is re-exported as `una::pac`:

```rust
let port = unsafe { &*una::pac::PORTB::ptr() };
let value = port.portb().read().bits();
```

Direct register access is unsafe and bypasses ownership checks.

## Example

```rust
use una::{Mode, Result, pin};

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
