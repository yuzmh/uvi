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
- renamed to `__uvi_setup`;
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

The function must return `()`. It is renamed to `__uvi_update`. The macro emits
an entry point exported as `main` in `.init9`:

```rust
#[unsafe(export_name = "main")]
#[unsafe(link_section = ".init9")]
pub extern "C" fn __uvi_main() -> ! {
    let mut state = __uvi_setup();
    ::uvi::irq::enable();
    loop {
        __uvi_update(&mut state);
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
use uvi::{Mode, pin};

let led = pin!(13, Mode::Output);
```

The number must be a constant expression. The macro returns a `StaticPin<13>`
and checks the pin number at compile time. With `pin-ownership` enabled it also
panics at run time if the pin is already owned. Use `StaticPin::claim` or
`Pin::new` when a `Result` is required.

## `pins!`

```rust
use uvi::{Mode, pins};

let (led, button) = pins![
    (13, Mode::Output),
    (2, Mode::InputPullup),
];
```

Each entry is `(number, mode)`. Every number is checked at compile time. The
result is a tuple of `StaticPin` values, because each pin has its own type.

## `adc!`

```rust
use uvi::adc;

let mut adc = adc!(14);
let value = adc.read();
```

Validates that the pin has an ADC channel at compile time, claims it as an
analog input, and returns `Adc`. Requires the `adc` feature.

## `pwm!`

```rust
use uvi::{Units, pwm};

let mut pwm = pwm!(9, 1.khz());
pwm.duty(50.percent());
pwm.start();
```

Validates that the pin has a PWM channel at compile time, claims it, and returns
`Pwm`. Requires the `pwm` feature.

## `uart!`

```rust
use uvi::{Units, uart, uart_buffers};

uart_buffers!(UART0_BUFFERS, 16);

let mut serial = uart!(0, 115_200.baud(), &UART0_BUFFERS);
serial.write_all(b"hello\r\n")?;
```

Validates the UART id at compile time, claims the standard TX/RX pins, and
returns `Uart`. The buffer set is supplied by the caller. Requires the `uart`
feature.

## `uart_buffers!`

```rust
use uvi::uart_buffers;

uart_buffers!(UART0_BUFFERS, 32);
```

Declares the static ring buffers for one UART instance. Supported capacities are
8, 16, 32, and 64 bytes. One buffer set belongs to one live `Uart`, so unused
USARTs do not reserve RAM.

## `spi!`

```rust
use uvi::{Units, spi};

let mut bus = spi!(4.mhz());
bus.select(true);
let value = bus.transfer(0x42);
bus.select(false);
```

Claims the standard SCK/MISO/MOSI/CS pins and returns `Spi`. Requires the `spi`
feature.

## `i2c!`

```rust
use uvi::{Units, i2c};

let mut bus = i2c!(100.khz());
let mut buffer = [0u8; 2];
bus.write_read(0x50, &[0x00], &mut buffer)?;
```

Claims the standard SDA/SCL pins and returns `I2c`. Requires the `i2c` feature.

## Construction failures

The compile-time macros validate pin numbers, ADC/PWM capability, and UART ids
at compile time. Runtime failures from invalid baud rates or unavailable
frequencies panic through the firmware's panic handler. With `pin-ownership`
enabled, a duplicate claim also panics. Use the underlying `Type::new`
constructors when a fallible path is required.

## Entry-point conflicts

Only one `main` symbol may exist. Combining `#[update]` with `#[main]`, or
defining multiple update functions, produces a linker error. `#[setup]` and
`#[update]` must be in the same module so the generated wrapper can see both
functions.

## See also

- [Interrupts](interrupts.md)
- [GPIO](gpio.md)
- [Concepts](concepts.md)
