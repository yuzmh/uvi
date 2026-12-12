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
  enforces pin ownership, converts typed units, and maps hardware status to
  `Error`.
- `uvi` selects an MCU, forwards features, and re-exports the API.
- `uvi-macros` generates entry points, interrupt bindings, and compile-time
  diagnostics.

## Ownership

A `Pin` is move-only. Claiming a pin records it in a compact bitmap; dropping
the handle releases it. Drivers take their pins by value, so a pin remains
claimed for the driver's lifetime.

```rust
use uvi::{Mode, Pin};

let mut led = Pin::new(13, Mode::Output)?;
led.high();
```

Use `pin!(13, Mode::Output)` when the number is a constant and an invalid pin
should be a compile error. The macro panics only if the pin is already owned at
run time.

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

This is an escape hatch; bypassing the high-level API also bypasses its
ownership checks.
