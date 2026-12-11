# una

`una` is a minimal embedded Rust framework for AVR microcontrollers. It combines
a small, direct public API with a zero-cost register layer that is designed to
be extended to other embedded architectures.

The framework currently supports the **ATmega328P** (Arduino Uno),
**ATmega2560** (Arduino Mega 2560), and **ATmega32U4** (Arduino Leonardo).

## Design

- `#![no_std]`, no heap, no `alloc`, no hidden scheduler.
- Low-level register operations in `una-hal`; ownership, validation, units, and
  errors in `una-core`.
- Compile-time configuration and static dispatch.
- Exclusive pin ownership with compile-time pin validation.
- Direct register access with a deliberate PAC escape hatch.
- Small Flash, SRAM, and stack footprints.

## Quick start

```rust
#![no_std]
#![no_main]

use core::panic::PanicInfo;

use una::{Mode, Pin, Timer, Units, pin, setup, update};

struct State {
    led: Pin,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    State {
        led: pin!(13, Mode::Output),
        timer: Timer::every(500.ms()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        state.led.toggle();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
```

`pin!(13, Mode::Output)` checks the board pin number at compile time.
This example also requires the `timer` feature.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `una` | Public facade, MCU selection, feature forwarding |
| `una-core` | High-level drivers, units, errors, scheduling |
| `una-hal` | Low-level zero-cost register operations |
| `una-macros` | Entry points, interrupt bindings, compile-time checks |

## Features

Default features are `gpio`, `delay`, `clock`, `uart`, `spi`, `i2c`, `adc`,
`pwm`, `eeprom`, `watchdog`, and `power`. The `timer` and `flash` features are
opt-in: the time base reserves Timer0, and flash writes require the
boot-loader section.

Exactly one MCU feature must be selected for firmware:

- `atmega328p`
- `atmega2560`
- `atmega32u4`

## Documentation

The user manual is built with MkDocs and the Read the Docs theme:

```sh
mkdocs serve
```

## License

MIT. See `LICENSE`.
