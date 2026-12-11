# una implementation contract

This document is the integration contract for the implementation. It defines
the public API, file ownership, and hardware rules so that work on different
modules does not overlap.

## Public facade

`una` re-exports:

```rust
pub use una_core::{
    Baud, Bytes, Current, Error, Frequency, Percent, Power, Result, Time, Units, Voltage,
};

pub use una_hal::clock::Clock;
pub use una_hal::interrupts;
pub use una_hal::pac::device as pac;

#[cfg(feature = "gpio")]
pub use una_hal::gpio::{Mode, Pin};

#[cfg(feature = "delay")]
pub use una_hal::delay::delay;

#[cfg(feature = "timer")]
pub use una_hal::time::{HwTimer, Instant, Timer};

#[cfg(feature = "uart")]
pub use una_hal::uart::Uart;

// ... one re-export block per optional driver.
```

Macros are always exported from `una_macros` as `setup`, `update`, `main`,
`irq`, `trap`, and `ram`.

## Entry-point ABI

- `#[setup]` renames the function to `__una_setup` and keeps its return type.
- `#[update]` renames the function to `__una_update` and emits:

```rust
#[unsafe(export_name = "main")]
#[link_section = ".init9"]
pub extern "C" fn __una_main() -> ! {
    let mut state = __una_setup();
    ::una::interrupts::enable();
    loop {
        __una_update(&mut state);
    }
}
```

  When the update function has no argument, no state binding is emitted.
- `#[main]` exports the user function itself as `main` in `.init9`. It does not
  enable interrupts.
- `#[irq(NAME)]` resolves `NAME` against the selected MCU vector table and emits
  an `extern "avr-interrupt"` wrapper with `#[export_name = "__vector_N"]`.
  Firmware using `#[irq]` needs `#![feature(abi_avr_interrupt)]`.
- `#[trap]` and `#[ram]` always produce a compile-time error on AVR.
- Duplicate entry points, duplicate vectors, and unknown vector names must
  produce compile-time errors.

## File ownership

The following files are owned by the coordinating agent and must not be edited
by module agents:

- `Cargo.toml`, `rust-toolchain.toml`, `.cargo/*`
- `crates/*/Cargo.toml`, `crates/*/build.rs`
- `crates/core/src/lib.rs`
- `crates/hal/src/lib.rs`, `pac.rs`, `clock.rs`, `interrupts.rs`
- `crates/una/src/lib.rs`
- `README.md`, `docs/*`

Module agents own only their assigned leaf files under
`crates/hal/src/`, `crates/core/src/`, or `crates/macros/src/`, plus their own
tests under the matching crate.

## Hardware rules

- Use `avr_device::<mcu>::<PERIPHERAL>::ptr()` to obtain register blocks. Never
  construct a PAC `Peripherals` value and never call `steal()` per access.
- All register accesses are volatile through the PAC methods or through
  `read_volatile`/`write_volatile`.
- GPIO register bases are `PINx`, with `DDRx` at `+1` and `PORTx` at `+2`.
- Multi-byte register writes that must be atomic are wrapped in
  `interrupts::free`.
- Pin ownership is tracked in a compact bitmap indexed by Arduino pin number.
  `Pin::new` claims a bit, `Drop` releases it, and `Error::PinInUse` is
  returned for a second claim.
- Pin maps are compile-time `match` functions for the selected MCU.
- Never expose a peripheral the selected MCU does not have.
- Every public item gets a `///` doc comment. Every `unsafe` block gets a
  safety comment.

## MCU state

| Resource | ATmega328P | ATmega2560 |
| --- | --- | --- |
| Digital pins | 0..=19 | 0..=69 |
| Analog pins | 14..=19 (ADC0..5) | 54..=69 (ADC0..15) |
| UART | id 0 only | id 0..=3 |
| SPI | id 0 | id 0 |
| I2C | id 0 | id 0 |
| Timer channels | TC0, TC1, TC2 | TC0..TC5 |
| EEPROM | 1024 B | 4096 B |

## Validation commands

```sh
# Host logic
cargo test -p una-core

# AVR library build
PATH="$HOME/.local/avr-toolchain/usr/bin:$PATH" \
RUSTFLAGS="-C target-cpu=atmega328p" \
cargo build -p una --target avr-none -F atmega328p -Zbuild-std=core --release

# Firmware example
cd examples/uno-blink && cargo build --release
```
