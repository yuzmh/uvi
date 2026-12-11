# una

`una` is a minimal embedded Rust framework for AVR microcontrollers. It combines
a small, direct public API with a zero-cost register layer that is designed to
be extended to other embedded architectures.

The framework currently supports the following AVR parts: the **ATmega328P**
and **ATmega328PB** (Arduino Uno pinout), **ATmega2560** (Arduino Mega 2560),
**ATmega32U4** and **ATmega16U4** (Arduino Leonardo pinout), **ATmega32U2** and
**ATmega16U2**, **ATmega1284P**, and the **ATtiny85**, **ATtiny84**, and
**ATtiny88**.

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

| Crate        | Responsibility                                        |
| ------------ | ----------------------------------------------------- |
| `una`        | Public facade, MCU selection, feature forwarding      |
| `una-core`   | High-level drivers, units, errors, scheduling         |
| `una-hal`    | Low-level zero-cost register operations               |
| `una-macros` | Entry points, interrupt bindings, compile-time checks |

## Features

Default features are `gpio`, `delay`, `clock`, `pwm`, `eeprom`, `watchdog`,
`power`, `pin-ownership`, `math`, `pid`, `filter`, `ramp`, `button`, `encoder`,
`stepper`, and `tone`; they exist on every supported MCU. `uart`, `spi`, `i2c`,
`adc`, `timer`, `flash`, and `servo` are opt-in. The `timer` feature reserves
Timer0 as the millisecond time base, flash writes require the boot-loader
section, and `servo` reserves Timer1.

```toml
[dependencies]
una = { version = "0.1", features = ["atmega328p", "uart", "timer"] }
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

## Built-in control helpers

The default feature set also ships the small pieces every project needs:

- `math`: `clamp`, `map`, `lerp`, `deadband`, `wrap`.
- `filter`: exponential, moving-average and median filters, plus hysteresis.
- `pid`: a fixed-point PID controller with anti-windup and derivative on
  measurement.
- `ramp`: per-call and time-based slew-rate limiting.
- `button`: debouncing with press, release, and long-press events.
- `encoder`: quadrature decoding with lost-sample detection.
- `stepper`: four-wire unipolar and step/direction drivers.
- `tone`: blocking square waves, melodies, and MIDI note numbers.
- `servo` (opt-in): up to eight channels on one 16-bit timer.

## Documentation

The user manual is built with MkDocs and the Read the Docs theme:

```sh
mkdocs serve
```

## License

MIT. See `LICENSE`.
