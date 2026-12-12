# uvi

[![CI](https://github.com/yuzmh/uvi/actions/workflows/ci.yml/badge.svg)](https://github.com/yuzmh/uvi/actions/workflows/ci.yml)
[![Docs](https://github.com/yuzmh/uvi/actions/workflows/docs.yml/badge.svg)](https://yuzmh.github.io/uvi/)
[![crates.io](https://img.shields.io/crates/v/uvi.svg)](https://crates.io/crates/uvi)
[![docs.rs](https://docs.rs/uvi/badge.svg)](https://docs.rs/uvi)

`uvi` is a minimal embedded Rust framework for AVR microcontrollers. It combines
a small, direct public API with a zero-cost register layer that is designed to
be extended to other embedded architectures.

The framework currently supports the following AVR parts: the **ATmega328P**
and **ATmega328PB** (Arduino Uno pinout), **ATmega2560** (Arduino Mega 2560),
**ATmega32U4** and **ATmega16U4** (Arduino Leonardo pinout), **ATmega32U2** and
**ATmega16U2**, **ATmega1284P**, and the **ATtiny85**, **ATtiny84**, and
**ATtiny88**.

## Status

`uvi` is **experimental**. It builds for all supported parts, and the host test
suite and Clippy pass with zero warnings, but it has not been validated on
physical hardware yet. Timing, electrical behaviour, and peripheral edge cases
remain unverified.

The workspace is published on crates.io as [`uvi`](https://crates.io/crates/uvi)
`0.1.0`, with [`uvi-core`](https://crates.io/crates/uvi-core),
[`uvi-hal`](https://crates.io/crates/uvi-hal),
[`uvi-macros`](https://crates.io/crates/uvi-macros), and
[`uvi-build`](https://crates.io/crates/uvi-build):

```toml
[dependencies]
uvi = { version = "0.1", features = ["atmega328p", "uart", "timer"] }
```

## Design

- `#![no_std]`, no heap, no `alloc`, no hidden scheduler.
- Low-level register operations in `uvi-hal`; ownership, validation, units, and
  errors in `uvi-core`.
- Compile-time configuration and static dispatch.
- Move-only pins, typed input/output pins, compile-time pin validation, and an
  optional runtime ownership registry.
- Direct register access with a deliberate PAC escape hatch.
- Small Flash, SRAM, and stack footprints.

## Quick start

```rust
#![no_std]
#![no_main]

use core::panic::PanicInfo;

use uvi::{Mode, StaticPin, Timer, Units, pin, setup, update};

struct State {
    led: StaticPin<13>,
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
This example also requires the `timer` feature. Complete projects live in
[`examples/`](https://github.com/yuzmh/uvi/tree/main/examples).

The pinned nightly toolchain, `avr-gcc`, and `build-std = ["core"]` are
required. See [Installation](https://github.com/yuzmh/uvi/blob/main/docs/install.md).

## Workspace

| Crate        | Responsibility                                        |
| ------------ | ----------------------------------------------------- |
| `uvi`        | Public facade, MCU selection, feature forwarding      |
| `uvi-core`   | High-level drivers, units, errors, scheduling         |
| `uvi-hal`    | Low-level zero-cost register operations               |
| `uvi-macros` | Entry points, interrupt bindings, compile-time checks |
| `uvi-build`  | Build-time MCU selection checks                       |

## Features

Default features are `gpio`, `delay`, `clock`, `pwm`, `eeprom`, `watchdog`, and
`power`; they exist on every supported MCU. `uart`, `spi`, `i2c`, `adc`,
`timer`, `flash`, `servo`, and the control helpers are opt-in. The
`pin-ownership` feature is opt-in: it adds a runtime registry that rejects a
second claim of the same pin. The `timer` feature reserves Timer0 as the
millisecond time base, flash writes require the boot-loader section, and
`servo` reserves Timer1.

```toml
[dependencies]
uvi = { version = "0.1", features = ["atmega328p", "uart", "timer"] }
```

Exactly one MCU feature must be selected for firmware:

- `atmega328p`
- `atmega328pb`
- `atmega2560`
- `atmega32u4`
- `atmega16u4`
- `atmega32u2` (also covers the ATmega16U2)
- `atmega1284p`
- `attiny85`
- `attiny84`
- `attiny88`

The ATmega16U4 uses `avr-device`'s ATmega32U4 PAC because the register map is
identical. The `-C target-cpu` value must match the selected feature.

## Optional control helpers

Enable the modules a project needs; unused drivers are removed by LTO:

- `filter`: exponential, moving-average and median filters, plus hysteresis.
- `pid`: a fixed-point PID controller with anti-windup and derivative on
  measurement.
- `ramp`: per-call slew-rate limiting.
- `button`: debouncing with press, release, and long-press events.
- `encoder`: quadrature decoding with lost-sample detection.
- `stepper`: four-wire unipolar and step/direction drivers.
- `tone`: blocking square waves, melodies, MIDI note numbers, and a non-blocking
  PWM tone.
- `servo`: up to eight channels on one 16-bit timer.

## Documentation

The user manual is published at <https://yuzmh.github.io/uvi/>. It is built with
MkDocs and the Read the Docs theme:

```sh
mkdocs serve
```

## Releases

Maintainers bump the workspace version, commit it, and push a matching `vX.Y.Z`
tag. The release workflow publishes `uvi-build`, `uvi-hal`, `uvi-macros`,
`uvi-core`, and `uvi` in order, then creates the GitHub release. It requires the
`CARGO_REGISTRY_TOKEN` repository secret.

## License

Licensed under either of
[Apache-2.0](https://github.com/yuzmh/uvi/blob/main/LICENSE-APACHE) or
[MIT](https://github.com/yuzmh/uvi/blob/main/LICENSE-MIT) at your option.
