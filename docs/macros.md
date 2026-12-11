# Macros

## Overview

| Macro | Kind | Purpose |
| --- | --- | --- |
| `#[setup]` | attribute | One-time firmware setup. |
| `#[update]` | attribute | Repeated loop with application state. |
| `#[main]` | attribute | Manual entry point. |
| `#[irq(NAME)]` | attribute | Bind a hardware interrupt vector. |
| `#[trap]` | attribute | Rejected on classic AVR. |
| `#[ram]` | attribute | Rejected on classic AVR. |
| `pin!` | function-like | Compile-time checked single pin. |
| `pins!` | function-like | Compile-time checked group of pins. |

## `#[setup]`

```rust
#[setup]
fn setup() -> State {
    State { /* ... */ }
}
```

- no arguments, generics, `async`, `const`, or explicit visibility;
- may return any type;
- renamed to `__una_setup`;
- must be in the same module as `#[update]`.

## `#[update]`

```rust
#[update]
fn update(state: &mut State) {
    // ...
}
```

Supported signatures:

```rust
fn update();
fn update(state: &mut T);
```

The function must return `()`. It is renamed to `__una_update`. The macro emits
an entry point exported as `main` in `.init9`:

```rust
#[unsafe(export_name = "main")]
#[unsafe(link_section = ".init9")]
pub extern "C" fn __una_main() -> ! {
    let mut state = __una_setup();
    ::una::irq::enable();
    loop {
        __una_update(&mut state);
    }
}
```

The no-argument form calls setup for its side effects and does not keep state.
Interrupts are enabled after setup and before the first update.

## `#[main]`

```rust
#[main]
fn run() -> ! {
    loop {
        // ...
    }
}
```

The function must be `fn() -> !`, no arguments or generics. It is exported as
`main` in `.init9` and does not enable interrupts or call setup.

## `#[irq]`

```rust
#[irq(TIMER1_COMPA)]
fn tick() {
    // ...
}
```

- exactly one vector name;
- no arguments, generics, `async`, or `const`;
- `fn()` or `fn() -> !`;
- handler may be `unsafe`;
- requires `#![feature(abi_avr_interrupt)]`;
- unknown vector names are compile errors.

The wrapper is `extern "avr-interrupt"` and is exported as `__vector_N`.

## `#[trap]`

Always a compile error on classic AVR. There is no conventional trap or
exception mechanism.

## `#[ram]`

Always a compile error on classic AVR. General SRAM is not executable.

## `pin!`

```rust
use una::{Mode, pin};

let led = pin!(13, Mode::Output);
```

The number must be a constant expression. The macro emits a const assertion
against `Pin::is_valid`, then calls `Pin::new`. An invalid pin is a compile
error; an ownership conflict panics at run time.

Use `Pin::new` when the pin number is dynamic or when a `Result` is required.

## `pins!`

```rust
use una::{Mode, pins};

let [led, button] = pins![
    (13, Mode::Output),
    (2, Mode::InputPullup),
];
```

Each entry is `(number, mode)`. Every number is checked at compile time. The
result is an array of `Pin` values.

## Entry-point conflicts

Only one `main` symbol may exist. Combining `#[update]` with `#[main]`, or
defining multiple update functions, produces a linker error. `#[setup]` and
`#[update]` must be in the same module so the generated wrapper can see both
functions.

## See also

- [Interrupts](interrupts.md)
- [GPIO](gpio.md)
- [Concepts](concepts.md)
