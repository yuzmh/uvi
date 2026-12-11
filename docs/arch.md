# Architecture

`una` is split into a low-level register layer and a high-level API layer.

```text
una  ->  una-core  ->  una-hal  ->  avr-device
 |            |
 +-> una-macros
```

- `una-hal` is the low-level layer. It exposes raw register operations with
  plain integers and small handles. It has no ownership types, no units, no
  errors, no heap, and no policy. For now every module has an AVR
  implementation; future architectures can add implementations behind the same
  small interfaces.
- `una-core` is the high-level layer. It owns pins, validates inputs, converts
  typed units, maps raw status codes to `Error`, and implements the public
  types such as `Pin`, `Uart`, `Spi`, `I2c`, `Adc`, `Pwm`, `Eeprom`,
  `Watchdog`, and `Power`. Pure types (`Time`, `Units`, `Error`, `Schedule`)
  are always available and host-testable.
- `una` is the facade. It selects an MCU, forwards features, and re-exports the
  public names. It also exposes the `pac` and `irq` escape hatches.
- `una-macros` generates entry points and interrupt bindings at compile time.

## Features

Exactly one MCU feature is required for firmware:

```text
atmega328p atmega2560
```

Default high-level functionality is `gpio`, `delay`, `clock`, `uart`, `spi`,
`i2c`, `adc`, `pwm`, `eeprom`, `watchdog`, and `power`. `timer` and `flash`
are opt-in: the time base reserves Timer0, and flash writes require the
boot-loader section.
`una` forwards each feature to `una-core`, which forwards the matching raw
module to `una-hal`.

On a host build, architecture-specific modules are not compiled, so the pure
core and the exact clippy command in the README work without an AVR
cross-compiler. AVR validation runs with explicit `--target avr-none` builds.
For `--all-features` tooling, both MCU features are enabled; the PAC selects
`atmega328p` as the tie-breaker. Firmware builds must enable exactly one MCU
feature.

## Register access

`una-hal` obtains register blocks from `avr_device::<mcu>::<PERIPHERAL>::ptr()`
or from documented AVR data-space addresses for ports. It never constructs a
PAC `Peripherals` singleton and never uses runtime lookup tables.

GPIO uses the AVR `PINx`/`DDRx`/`PORTx` layout (`+0`, `+1`, `+2`).
Read-modify-write sequences run inside a short critical section; toggling
writes the `PINx` toggle register.

## Timing

The millisecond source is Timer0 CTC compare-match A. The ISR lives in the
low-level HAL and increments a wrapping `u32`. The interrupt entry point is kept
alive through LTO with a `#[used]` reference. `una-core` implements `Instant`,
`Timer`, and `HwTimer` on top of the raw millisecond and Timer1 operations.

`Timer` wraps the eight-byte `Schedule` primitive. Periodic timers advance by
one period and resynchronise after a long stall; one-shot timers disarm after
firing. Resolution is 1 ms.

## Ownership

`Pin` is move-only. Constructing one claims a bit in a compact bitmap in
`una-core`; dropping it releases the bit. Peripherals take pins by value, so a
pin stays claimed for the driver's lifetime. A second claim returns
`Error::PinInUse`.

Timer-wide PWM frequency and channel counts are kept in a small static record.
Conflicting frequencies return `Error::Conflict`.

## Validation limits

The QEMU `arduino-uno`/`arduino-mega-2560-v3` models are useful for checking
startup, UART, GPIO writes, timer register programming, and firmware size. They
do not model GPIO readback, Timer0/Timer2 compare interrupts, or general
interrupt delivery reliably. `scripts/check.sh` therefore checks UART banners
and the `uno-selftest` stages rather than claiming that the Timer0 interrupt ran
in QEMU. The interrupt entry points are verified separately in the ELF with
`avr-nm`/`avr-objdump`, and the scheduling logic is host-tested. Real-hardware
timing still requires a board.

## Errors and allocation

`Error` is a one-byte `repr(u8)` enum. Library code never formats, allocates,
panics, or blocks unboundedly. Invalid dynamic values return compact `Result`
values. Unsupported hardware capabilities are absent from the compiled API.

## Naming

Files use short, focused names. Long concepts are abbreviated when the
abbreviation is clearer (`sched`, `elec`, `irq`, `vec`), while common
five-letter names such as `clock`, `delay`, `power`, and `watchdog` stay
spelled normally.
