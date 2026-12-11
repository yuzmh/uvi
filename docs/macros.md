# Macros

## Overview

| Macro          | Kind          | Purpose                               |
| -------------- | ------------- | ------------------------------------- |
| `#[setup]`     | attribute     | One-time firmware setup.              |
| `#[update]`    | attribute     | Repeated loop with application state. |
| `#[main]`      | attribute     | Manual entry point.                   |
| `#[irq(NAME)]` | attribute     | Bind a hardware interrupt vector.     |
| `#[trap]`      | attribute     | Rejected on classic AVR.              |
| `#[ram]`       | attribute     | Rejected on classic AVR.              |
| `pin!`         | function-like | Compile-time checked single pin.      |
| `pins!`        | function-like | Compile-time checked group of pins.   |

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

## `try_pin!` and `try_pins!`

```rust
use una::{Mode, try_pin, try_pins};

let pin = try_pin!(13, Mode::Output)?;
let pins = try_pins![
    (13, Mode::Output),
    (2, Mode::InputPullup),
];
```

`try_pin!` returns `Result<Pin>`. `try_pins!` returns an array of
`Result<Pin>` values. Both still validate the pin number at compile time; only
ownership and runtime construction remain fallible.

## `pin_alias!`

```rust
use una::{Mode, pin_alias};

pin_alias!(status_led, 13, Mode::Output);

let led = status_led();
```

The macro defines a `pub fn` that returns the aliased pin. Use a `snake_case`
name. Each call claims the pin.

## `adc!`

```rust
use una::adc;

let mut adc = adc!(14);
let value = adc.read();
```

Validates that the pin has an ADC channel at compile time, claims it as an
analog input, and returns `Adc`. Requires the `adc` feature.

## `pwm!`

```rust
use una::{Units, pwm};

let mut pwm = pwm!(9, 1.khz());
pwm.duty(50.percent());
pwm.start();
```

Validates that the pin has a PWM channel at compile time, claims it, and returns
`Pwm`. Requires the `pwm` feature.

## `uart!`

```rust
use una::{Units, uart};

let mut serial = uart!(0, 115_200.baud());
serial.write_all(b"hello\r\n")?;
```

Validates the UART id at compile time, claims the standard TX/RX pins, and
returns `Uart`. Requires the `uart` feature.

## `spi!`

```rust
use una::{Units, spi};

let mut bus = spi!(4.mhz());
bus.select(true);
let value = bus.transfer(0x42);
bus.select(false);
```

Claims the standard SCK/MISO/MOSI/CS pins and returns `Spi`. Requires the `spi`
feature.

## `i2c!`

```rust
use una::{Units, i2c};

let mut bus = i2c!(100.khz());
let mut buffer = [0u8; 2];
bus.write_read(0x50, &[0x00], &mut buffer)?;
```

Claims the standard SDA/SCL pins and returns `I2c`. Requires the `i2c` feature.

## Construction failures

The compile-time macros validate pin numbers, ADC/PWM capability, and UART ids
at compile time. Runtime failures from ownership conflicts, invalid baud rates,
or unavailable frequencies panic through the firmware's panic handler. Use the
`try_*` variants or the underlying `Type::new` constructors when a fallible path
is required.

## Entry-point conflicts

Only one `main` symbol may exist. Combining `#[update]` with `#[main]`, or
defining multiple update functions, produces a linker error. `#[setup]` and
`#[update]` must be in the same module so the generated wrapper can see both
functions.

## See also

- [Interrupts](interrupts.md)
- [GPIO](gpio.md)
- [Concepts](concepts.md)
