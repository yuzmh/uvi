# AGENTS.md

## Project

`una` is a minimal embedded Rust framework for AVR. Current targets are the
ATmega328P, ATmega2560, and ATmega32U4. The framework is `no_std`,
allocation-free, and built around direct register access.
## Toolchain

- Use the pinned nightly from `rust-toolchain.toml` with `rust-src`.
- AVR linking requires `avr-gcc`, `avr-binutils`, and `avr-libc`.
- Build firmware with `target = "avr-none"` and `build-std = ["core"]`.
## Workspace

| Path | Role |
| --- | --- |
| `crates/una` | Public facade, MCU selection, feature forwarding |
| `crates/core` | High-level API, units, errors, ownership |
| `crates/hal` | Low-level register operations |
| `crates/macros` | Entry-point and interrupt procedural macros |
## Commands

```sh
cargo fmt --all -- --check
cargo test -p una-core
cargo clippy --workspace --all-targets --all-features -- \
  -D warnings -W clippy::pedantic -W clippy::nursery
mkdocs build --strict
```
AVR build, from the repository root:
```sh
RUSTFLAGS="-C target-cpu=atmega328p" cargo build -p una --target avr-none \
  --release -F atmega328p -Zbuild-std=core
```
Use `atmega2560` and `-C target-cpu=atmega2560` for the Mega.

## Architecture rules
- Keep the dependency direction `una -> una-core -> una-hal`.
- `una-hal` performs raw register access with plain integers and handles.
- `una-core` owns validation, units, errors, pin ownership, and policies.
- Keep feature names identical to module names.
- Exactly one MCU feature is selected for AVR firmware.
- Prefer `avr-device` register blocks and fixed PAC pointer constants.
- Do not construct a PAC `Peripherals` singleton.
- Do not expose hardware that the selected MCU does not have.

## Code rules

- Use `#![no_std]`; no heap, allocation, runtime dispatch, or hidden scheduler.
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

- Host-test pure logic with `cargo test -p una-core`.
- Run the exact Clippy command above with zero warnings.
- Build the AVR target for every affected MCU and feature set.
- Use QEMU only for startup, UART, and register-flow checks. It does not model
  GPIO readback or Timer0/Timer2 interrupts reliably.
- Do not claim hardware validation without a physical board.

## Documentation

User documentation lives in `docs/` and is built with MkDocs using the Read the
Docs theme. Keep `mkdocs.yml` navigation in sync. Do not add development notes
to `docs/`.

## License

MIT. The only license file is `LICENSE`.
