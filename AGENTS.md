# AGENTS.md

## Project

`uvi` is a minimal embedded Rust framework for AVR. Current targets are the
ATmega328P/328PB, ATmega2560, ATmega32U4/16U4, ATmega32U2/16U2, ATmega1284P,
and ATtiny85/84/88. It is `no_std`, allocation-free, and uses direct registers.

## Toolchain

- Use the pinned nightly from `rust-toolchain.toml` with `rust-src`, `rustfmt`, and `clippy`, plus `avr-gcc`, `avr-binutils`, and `avr-libc` for linking.
- Build firmware with `target = "avr-none"` and `build-std = ["core"]`.

## Workspace

| Path            | Role                                              |
| --------------- | ------------------------------------------------- |
| `crates/uvi`    | Public facade, MCU selection, feature forwarding  |
| `crates/core`   | High-level API, units, errors, optional ownership |
| `crates/hal`    | Low-level register operations                     |
| `crates/macros` | Entry-point and interrupt procedural macros       |
| `crates/build`  | Build-time MCU checks (`uvi-build`, host only)    |
| `examples/`     | Standalone firmware examples                      |

## Commands

```sh
cargo fmt --all -- --check
cargo test -p uvi-core
cargo clippy --workspace --all-targets --all-features -- \
  -D warnings -W clippy::pedantic -W clippy::nursery
cargo deny --all-features check
mkdocs build --strict
```

AVR build, from the repository root:

```sh
RUSTFLAGS="-C target-cpu=atmega328p" cargo build -p uvi --target avr-none \
  --release -F atmega328p -Zbuild-std=core
```

Firmware examples are standalone workspaces:

```sh
cd examples/blink && cargo build --release
cd examples/serial && cargo build --release
```

## Architecture rules

- Keep the dependency direction `uvi -> uvi-core -> uvi-hal`.
- `uvi-hal` performs raw register access with plain integers and handles.
- `uvi-core` owns validation, units, errors, the optional pin registry, and
  policies.
- Keep feature names identical to module names.
- Exactly one MCU feature is selected for AVR firmware.
- Prefer `avr-device` register blocks and fixed PAC pointer constants.
- Do not construct a PAC `Peripherals` singleton.
- Do not expose hardware that the selected MCU does not have.

## Code rules

- Use `#![no_std]` in firmware crates; no heap, allocation, runtime dispatch,
  or hidden scheduler. `uvi-build` runs on the host and may use `std`.
- Use short, focused file names and a flat module layout.
- Keep files below 400 lines; never exceed 500.
- Document every public item with English rustdoc.
- Use `///` for API documentation and concise `//` comments for invariants.
- Group imports by origin: core, external, internal.
- Do not use `unwrap`, `expect`, `panic!`, `todo!`, or `unimplemented!` in
  library code.
- Do not add `#[allow(...)]` suppressions; fix the warning.
- Every unsafe block needs a `SAFETY:` justification.
- Multi-byte register updates and shared-state access use `irq::free`.
- Keep flash write/erase `unsafe`; `SPM` requires boot-section execution.

## Validation

- Host-test pure logic with `cargo test -p uvi-core`.
- Run the exact Clippy command above with zero warnings.
- Build the AVR target for every affected MCU and feature set.
- Use QEMU only for startup, UART, and register-flow checks. It does not model
  GPIO readback or Timer0/Timer2 interrupts reliably.
- Do not claim hardware validation without a physical board.

## Documentation

User documentation lives in `docs/` and is built with MkDocs using the Read the
Docs theme. Keep `mkdocs.yml` navigation in sync. Do not add development notes
to `docs/`.
