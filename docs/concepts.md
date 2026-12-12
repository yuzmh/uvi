# Concepts

## Layering

`uvi` is split into four crates:

```text
uvi -> uvi-core -> uvi-hal -> avr-device
uvi -> uvi-macros
```

- `uvi-hal` contains low-level register operations. Its APIs use plain integers,
  booleans, and small handles. It performs no ownership policy.
- `uvi-core` contains the public high-level types. It validates arguments,
  enforces the optional pin-ownership registry, converts typed units, and maps
  hardware status to `Error`.
- `uvi` selects an MCU, forwards features, and re-exports the API.
- `uvi-macros` generates entry points, interrupt bindings, and compile-time
  diagnostics.

## Ownership

A `Pin` is move-only, and drivers take their pins by value, so a pin stays with
the driver for its lifetime. The optional `pin-ownership` feature adds a compact
runtime bitmap: claiming records the pin, dropping releases it, and a second
claim returns `Error::PinInUse`. It is off by default; enable it when drivers and
raw pins may address the same pad.

```rust
use uvi::{Mode, Pin};

let mut led = Pin::new(13, Mode::Output)?;
led.high();
```

Use `pin!(13, Mode::Output)` when the number is a constant and an invalid pin
should be a compile error. With `pin-ownership` enabled, the macro also panics
at run time if the pin is already owned.

## Errors

`Error` is a one-byte `repr(u8)` enum. Library code does not format, allocate,
or panic. Invalid dynamic values return `Result<T, Error>`.

## Units

`Time`, `Frequency`, `Baud`, `Voltage`, `Current`, `Power`, `Percent`, and
`Bytes` are integer newtypes. The `Units` extension trait attaches units to
integer literals:

```rust
use uvi::Units;

let period = 500.ms();
let rate = 115_200.baud();
let duty = 50.percent();
```

Conversions saturate rather than overflow. `Time` stores whole microseconds;
sub-microsecond input rounds up.

## Compile-time configuration

- Exactly one MCU feature is selected per firmware build.
- Pin numbers can be checked at compile time with `pin!`.
- Interrupt names are resolved to vector numbers by `#[irq]`.
- Unsafe or unsupported hardware features are rejected at compile time or absent
  from the API.

## Register access

Drivers use `avr_device` register blocks. The PAC is re-exported as
`uvi::pac` for deliberate low-level access:

```rust
let port = unsafe { &*uvi::pac::PORTB::ptr() };
```

This is an escape hatch; bypassing the high-level API also bypasses the optional
pin-ownership registry.
