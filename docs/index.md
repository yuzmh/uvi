# una

`una` is a minimal embedded Rust framework for AVR microcontrollers. It provides
a concise high-level API while keeping the underlying hardware operations
visible, predictable, and zero-cost.

## Supported devices

| Device | Board |
| --- | --- |
| ATmega328P | Arduino Uno |
| ATmega2560 | Arduino Mega 2560 |
| ATmega32U4 | Arduino Leonardo |

The HAL is organised in architecture-specific modules so that additional
embedded families can be added without changing the public API.

## Design principles

- No heap, `alloc`, background executor, or dynamic dispatch.
- Low-level register access isolated in `una-hal`.
- Ownership, validation, units, and errors isolated in `una-core`.
- Compile-time configuration and static dispatch.
- Exclusive pin and peripheral ownership.
- Small code and data footprints; unused drivers contribute no firmware.

## A first program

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

Enable the `timer` feature for this example. The `pin!` macro verifies that the
selected MCU exposes pin 13.

## Crate organisation

| Crate | Role |
| --- | --- |
| `una` | Public facade and re-exports |
| `una-core` | High-level drivers and portable primitives |
| `una-hal` | Low-level register operations |
| `una-macros` | Procedural entry and interrupt macros |

## Next steps

- [Installation](install.md)
- [Concepts](concepts.md)
- [GPIO](gpio.md)
- [Features and support](features.md)
