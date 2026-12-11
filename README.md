# una

`una` is a minimal embedded Rust framework for AVR microcontrollers. It favours
direct register access, compile-time configuration, and a small predictable
footprint over layers of abstraction.

The first supported devices are the ATmega328P (Arduino Uno) and ATmega2560
(Arduino Mega 2560). The target is `avr-none` on nightly Rust.

```rust
#![no_std]
#![no_main]

use una::{Mode, Pin, Timer, Units, setup, update};

struct State {
    led: Pin,
    timer: Timer,
}

#[setup]
fn setup() -> State {
    let Ok(led) = Pin::new(13, Mode::Output) else {
        loop {}
    };

    State {
        led,
        timer: Timer::every(500.ms()),
    }
}

#[update]
fn update(state: &mut State) {
    if state.timer.ready() {
        state.led.toggle();
    }
}
```

This example requires the `timer` feature in addition to an MCU feature.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `una` | Small public facade and re-exports |
| `una-core` | Typed units, errors, scheduling primitives |
| `una-hal` | AVR drivers written directly over `avr-device` registers |
| `una-macros` | Entry points, interrupt bindings, unsupported-feature checks |

## Toolchain

The repository pins a nightly toolchain in `rust-toolchain.toml` and needs
`rust-src` for `build-std = ["core"]`. An AVR GCC toolchain is required for
linking. `scripts/toolchain.sh` documents one way to obtain one without root.

Build an example:

```sh
cd examples/uno-blink
cargo build --release
```

Flash the resulting ELF with `avrdude` or run it in QEMU:

```sh
qemu-system-avr -M arduino-uno -bios target/avr-none/release/uno-blink.elf -serial stdio -display none
```

## Features

Exactly one MCU feature must be selected:

- `atmega328p`
- `atmega2560`

Default functionality is GPIO, typed units, blocking delays, and the entry
macros. Optional features are `timer`, `uart`, `spi`, `i2c`, `adc`, `pwm`,
`eeprom`, `watchdog`, and `power`. A feature that the selected MCU cannot
support is not compiled into the API.

## Design rules

- No heap, no `alloc`, no hidden scheduler, no runtime dispatch.
- Register access is direct and volatile; unused drivers contribute no code.
- All pin and peripheral ownership is checked at run time with compact state.
- Frequencies, baud rates, and pin maps are resolved at compile time where
  possible; invalid dynamic values return a compact `Error`.
