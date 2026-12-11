# Interrupts and entry points

## Setup and update

```rust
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

`#[setup]` runs once. `#[update]` runs repeatedly with mutable access to the
state returned by setup. The generated `main` symbol lives in `.init9`, keeps
the state on the main stack, and enables global interrupts after setup.

The setup and update functions must be declared in the same module.

## Manual entry point

```rust
use una::{Mode, Pin, main};

#[main]
fn run() -> ! {
    let mut led = Pin::new(13, Mode::Output).unwrap();
    loop {
        led.toggle();
    }
}
```

`#[main]` exports a `fn() -> !` as the application entry point. It does not
enable interrupts, call setup, or create a state value.

Example code may use `unwrap`; library code must not.

## Interrupt handlers

```rust
#![feature(abi_avr_interrupt)]

use una::{irq, setup, update};

#[irq(TIMER1_COMPA)]
fn tick() {
    // handler body
}
```

`#[irq(NAME)]` resolves `NAME` against the selected MCU vector table and emits
an `extern "avr-interrupt"` wrapper exported as `__vector_N`. Firmware using
`#[irq]` must enable the experimental AVR interrupt ABI with
`#![feature(abi_avr_interrupt)]`.

Unknown vector names are compile errors. Duplicate handlers for the same vector
are linker errors.

## Critical sections

```rust
use una::irq;

let value = irq::free(|| {
    // interrupts disabled here
    42
});
```

`irq::free` saves and restores the previous interrupt state, so it nests
correctly and is safe inside an interrupt handler. `enable`, `disable`, and
`are_enabled` are also available.

## Unsupported AVR features

`#[trap]` and `#[ram]` always produce compile errors on classic AVR:

- classic AVR has no conventional CPU trap or exception model;
- general SRAM is not executable; code runs from flash.

Bind the relevant peripheral vector with `#[irq]` instead.
