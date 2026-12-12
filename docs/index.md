# uvi

`uvi` is a minimal embedded Rust framework for AVR microcontrollers. It provides
a concise high-level API while keeping the underlying hardware operations
visible, predictable, and zero-cost.

!!! warning "Experimental status"

    `uvi` builds for every supported part and passes the host test suite and
    Clippy with zero warnings, but it has not been validated on physical
    hardware. Timing, electrical behaviour, and peripheral edge cases remain
    unverified. The crates are published on crates.io as
    [`uvi` 0.1.0](https://crates.io/crates/uvi).

## Supported devices

| Device      | Board              | Feature       |
| ----------- | ------------------ | ------------- |
| ATmega328P  | Arduino Uno        | `atmega328p`  |
| ATmega328PB | Arduino Uno pinout | `atmega328pb` |
| ATmega2560  | Arduino Mega 2560  | `atmega2560`  |
| ATmega32U4  | Arduino Leonardo   | `atmega32u4`  |
| ATmega16U4  | —                  | `atmega16u4`  |
| ATmega32U2  | —                  | `atmega32u2`  |
| ATmega1284P | —                  | `atmega1284p` |
| ATtiny85    | —                  | `attiny85`    |
| ATtiny84    | —                  | `attiny84`    |
| ATtiny88    | —                  | `attiny88`    |

The ATmega32U2 feature also covers the ATmega16U2. Peripheral availability
differs between parts; see [Features and support](features.md).

The HAL is organised in architecture-specific modules so that additional
embedded families can be added without changing the public API.

## Design principles

- No heap, `alloc`, background executor, or dynamic dispatch.
- Low-level register access isolated in `uvi-hal`.
- Validation, units, errors, and optional pin ownership isolated in `uvi-core`.
- Compile-time configuration and static dispatch.
- Move-only pins, typed input/output pins, optional pin ownership, and exclusive peripheral ownership.
- Small code and data footprints; unused drivers contribute no firmware.

## A first program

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

Enable the `timer` feature for this example. The `pin!` macro verifies that the
selected MCU exposes pin 13.

## Crate organisation

| Crate        | Role                                       |
| ------------ | ------------------------------------------ |
| `uvi`        | Public facade and re-exports               |
| `uvi-core`   | High-level drivers and portable primitives |
| `uvi-hal`    | Low-level register operations              |
| `uvi-macros` | Procedural entry and interrupt macros      |

## Next steps

- [Installation](install.md)
- [Concepts](concepts.md)
- [GPIO](gpio.md)
- [PID](pid.md)
- [Servo](servo.md)
- [Features and support](features.md)
