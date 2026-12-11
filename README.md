# una

`una` is a minimal embedded Rust framework. It combines an Arduino-like top
level with a deliberately thin, direct register layer.

```rust
#![no_std]
#![no_main]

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
```

This example requires the `timer` feature in addition to an MCU feature.
`pin!(13, Mode::Output)` validates the pin number at compile time and panics
only if the pin is already owned at run time.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `una` | Small public facade and re-exports |
| `una-core` | High-level API, typed units, errors, scheduling |
| `una-hal` | Low-level, zero-cost register operations |
| `una-macros` | Entry points, interrupt bindings, compile-time checks |

`una-core` owns the public types and policies. `una-hal` contains only raw
operations with plain integers and small handles, so further architectures can
be added behind the same interfaces. See `docs/arch.md`, `docs/caps.md`, and
`docs/roadmap.md`.

## Toolchain

The repository pins a nightly toolchain with `rust-src`. AVR linking needs an
AVR GCC toolchain; `scripts/tool.sh` documents one way to obtain it without
root.

Build an example:

```sh
cd examples/uno-blink
cargo build --release
```

Run it in QEMU:

```sh
qemu-system-avr -M arduino-uno \
  -bios target/avr-none/release/uno-blink.elf \
  -serial stdio -display none
```

## Features

Exactly one MCU feature must be selected for firmware:

- `atmega328p`
- `atmega2560`

Default functionality is `gpio`, `delay`, `clock`, `uart`, `spi`, `i2c`, `adc`,
`pwm`, `eeprom`, `watchdog`, and `power`. `timer` and `flash` are opt-in
because the time base reserves Timer0 and flash writes require the boot-loader
section.

## Checks

```sh
cargo test -p una-core
cargo clippy --workspace --all-targets --all-features -- \
  -D warnings -W clippy::pedantic -W clippy::nursery
scripts/check.sh
```

`scripts/check.sh` additionally builds both AVR targets, all feature
combinations, examples, firmware sizes, and QEMU smoke tests.

## Design rules

- No heap, no `alloc`, no hidden scheduler, no runtime dispatch.
- Low-level HAL, high-level core, tiny facade.
- Register access is direct and volatile; unused drivers contribute no code.
- Pins and peripherals have exclusive ownership.
- Invalid dynamic values return compact errors; static mistakes are compile
  errors.
