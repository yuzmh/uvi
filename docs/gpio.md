# GPIO

## Creating a pin

```rust
use una::{Pin, Mode};

let mut pin = Pin::new(13, Mode::Output)?;
```

`Pin::new` returns `Result<Pin, Error>`. It fails for an unknown board pin or a
pin that is already owned.

For constant pin numbers, use the macro:

```rust
use una::{Mode, pin};

let led = pin!(13, Mode::Output);
```

The pin number is validated at compile time. An invalid number is a compile
error; a runtime ownership conflict panics.

## Modes

| Mode | AVR behaviour |
| --- | --- |
| `Input` | High-impedance input |
| `Output` | Push-pull output, starts low |
| `InputPullup` | Input with internal pull-up |
| `InputPulldown` | Unsupported; returns `Error::UnsupportedMode` |
| `Analog` | Input with the digital buffer disabled on ADC-capable pins |
| `OutputOpenDrain` | Released high or driven low |
| `OutputOpenDrainPullup` | Released high through the internal pull-up or driven low |

AVR has no internal pull-down. Open-drain modes are implemented by switching
between output-low and high-impedance, which is electrically equivalent when an
external or internal pull-up is present.

```rust
pin.mode(Mode::InputPullup)?;
let mode = pin.get_mode();
```

Changing to an unsupported mode returns an error and leaves the previous mode
active. For `Pin::new`, a failed construction releases the claim.

## Operations

```rust
pin.high();
pin.low();
pin.write(true);
pin.toggle();

let level = pin.read();
let number = pin.number();
```

For open-drain modes, `high()` releases the line and `low()` drives it low.
`toggle()` switches between those two states.

## Ownership

`Pin` is not `Copy` or `Clone`. Dropping it releases the board pin. A driver
such as `Uart`, `Spi`, `I2c`, `Adc`, or `Pwm` stores its pins, so they stay
claimed until the driver is dropped.

## Escape hatch

The selected PAC is available through `una::pac`. Direct register access is
unsafe and bypasses pin ownership checks.
