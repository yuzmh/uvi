# Implementation contract

## Dependency direction

```text
una -> una-core -> una-hal -> avr-device
una -> una-hal (only pac and irq escape hatches)
una -> una-macros
```

`una-hal` must not depend on `una-core`. Low-level modules expose raw register
operations with plain `u8`/`u16`/`bool`/`Option`/status values. Ownership,
units, validation, and `Error` mapping belong in `una-core`.

## Entry points

- `#[setup]` renames the function to `__una_setup`.
- `#[update]` renames the function to `__una_update` and emits a `main` symbol
  in `.init9` that calls setup, enables interrupts through `::una::irq`, and
  loops over update.
- `#[main]` exports a manual `fn() -> !` entry point in `.init9` without
  enabling interrupts.
- `#[irq(NAME)]` resolves the name against the selected MCU vector table and
  emits an `extern "avr-interrupt"` wrapper named `__vector_N`. Firmware using
  it needs `#![feature(abi_avr_interrupt)]`.
- `#[trap]` and `#[ram]` are compile-time errors on classic AVR.

## High-level API

`una-core` owns:

- `Pin`, `Mode` and pin ownership. Modes: input, output, input pull-up,
  input pull-down, analog, open-drain, and open-drain with pull-up.
  Unsupported combinations return `Error::UnsupportedMode`.
- `Uart`, `Spi`, `SpiPins`, `SpiMode`, `I2c`.
- `Adc`, `Pwm`.
- `Eeprom`, `Watchdog`, `Power`, `SleepMode`, `Peripheral`.
- `Clock`, `Instant`, `Timer`, `HwTimer`, `delay`.
- `Time`, `Frequency`, `Baud`, electrical units, `Units`, `Error`,
  `Result`, `Schedule`.

`una` re-exports these names behind the matching features. When a feature is
off, the type is absent from the API.

## Low-level HAL

Each raw module is feature-gated and architecture-gated. Current AVR modules:

- `gpio`: pin map, mode, read, write, toggle.
- `clock`: CPU frequency constants.
- `delay`: busy-wait microseconds.
- `timer`: Timer0 millisecond source, Timer1 raw counter (`timer` feature).
- `uart`, `spi`, `i2c`, `adc`, `pwm`: raw register operations.
- `eeprom`, `flash`, `watchdog`, `power`: raw system and program-memory
  operations.
- `irq`: critical sections and global interrupt control.
- `pac`: selected `avr-device` register definitions.

Every HAL function is `#[inline]` where it is a single register operation.
Unused drivers contribute no code.

## Hardware rules

- Use `avr_device::<mcu>::<PERIPHERAL>::ptr()` or documented AVR port
  addresses. Never create a PAC `Peripherals` singleton.
- Volatile accesses only.
- Multi-byte register updates and port read-modify-write sequences run inside
  `irq::free`.
- Pin ownership is a compact bitmap indexed by board pin number in the
  high-level core.
- Timer0 is the time base when `timer` is enabled; PWM on Timer0 returns
  `Error::Conflict`.
- Timer1 is shared between `HwTimer` and PWM; document the conflict.
- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, or `allow`
  suppressions in library code.

## File naming

Short, focused names. Long concepts use abbreviations (`sched`, `elec`, `vec`,
`unsup`), while ordinary five-letter names (`clock`, `delay`, `power`,
`watchdog`) stay unchanged.

## Validation

```sh
cargo test -p una-core
cargo clippy --workspace --all-targets --all-features -- \
  -D warnings -W clippy::pedantic -W clippy::nursery

export PATH="$HOME/.local/avr-toolchain/usr/bin:$PATH"
RUSTFLAGS="-C target-cpu=atmega328p" cargo build -p una --target avr-none \
  --release -F atmega328p,gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,flash,watchdog,power \
  -Zbuild-std=core
```
