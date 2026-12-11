# Design

`una` is organised as four crates with a deliberately narrow dependency graph:

```text
una  ->  una-hal  ->  una-core
 |          |
 +-> una-macros
```

`una-core` has no dependencies and no hardware code. `una-hal` depends on
`avr-device` for register metadata and on `una-core` for units and errors.
`una-macros` is a proc-macro crate and knows only the selected MCU's vector
table. `una` is a facade: it selects an MCU, forwards features, and re-exports
the public names. It contains no driver logic.

## Compile-time selection

Exactly one of `atmega328p` or `atmega2560` must be enabled. The selection
reaches `avr-device` as a device feature, reaches `una-macros` for vector
resolution, and is checked again in both `una` and `una-hal` with
`compile_error!`. Firmware also selects an LLVM CPU (`-C target-cpu=...`) and
the matching linker script (`-mmcu=...`); the example `.cargo/config.toml`
files show the complete invocation.

Peripheral features are additive and precise:

```text
gpio delay timer uart spi i2c adc pwm eeprom watchdog power
```

A driver module is compiled only when its feature is on. GPIO, delay, the
typed units, and the entry macros are the default surface. `avr-device` is
built with `default-features = false`; only the selected device feature is
enabled.

## Register access

Drivers use `avr_device::<mcu>::<PERIPHERAL>::ptr()` and dereference the PAC's
register block. This keeps every address and bit layout at compile time and
avoids a runtime peripheral singleton. No driver calls `Peripherals::steal()`.

GPIO uses the documented AVR port layout directly: `PINx` is the base, `DDRx`
is `base + 1`, and `PORTx` is `base + 2`. Pin numbers are resolved by a
compile-time `match` for each supported board. A pin stores its base address,
mask, number, and mode; high/low updates use a short critical section so an
interrupt cannot lose an unrelated bit on the same port. Toggling writes the
mask to `PINx`, which is atomic in hardware.

## Ownership

A `Pin` is move-only. Constructing one claims a bit in a compact static bitmap,
and dropping it releases the bit. Passing pins into `Uart`, `Spi`, `I2c`,
`Adc`, or `Pwm` moves them into the driver, so the pin stays claimed for the
driver's lifetime. A second construction of the same pin returns
`Error::PinInUse`.

Timers that are shared between drivers use small static configuration
records. The PWM driver refuses a timer whose frequency is already in use by a
channel with a different frequency, and the time base owns Timer0 when the
`timer` feature is enabled.

## Time

`Time` is a `u32` count of microseconds. This gives 1 us resolution, a range of
about 71 minutes, and conversions that are a few integer instructions. Values
that do not fit saturate.

`Instant` is a `u32` millisecond counter maintained by the Timer0 compare-match
ISR. The ISR is one increment; `Instant::now` reads it inside a short critical
section. The counter wraps after about 49 days, and elapsed-time arithmetic is
explicitly wrapping.

`Timer` wraps the eight-byte `Schedule` primitive from `una-core`. `every`
repeats and advances by exactly one period, resynchronising instead of
spinning if the application falls far behind. `after` fires once. Both use a
1 ms resolution.

A `HwTimer` is a separate, explicit resource on 16-bit Timer1. It is stopped
until `start` and exposes its count directly. It does not secretly feed the
software clock.

## Entry points

`#[setup]` and `#[update]` generate a single `main` symbol in `.init9`, which
is where avr-libc 2.3+ expects the application entry. The generated loop keeps
the state on the main stack, enables interrupts after setup, and calls update
forever. `#[main]` is the manual alternative and does not touch the interrupt
flag.

`#[irq(NAME)]` resolves a name to an avr-libc vector number at compile time and
emits an `extern "avr-interrupt"` wrapper. No vector table is built at runtime
and no callback pointers are stored. `#[trap]` and `#[ram]` are compile-time
errors because classic AVR has no conventional exception model and cannot
execute general code from SRAM.

## Error model

`Error` is a one-byte `repr(u8)` enum. Library code never formats, allocates,
or panics. Dynamic values that cannot be validated at compile time (a pin
number passed to `Pin::new`, a baud rate, a bus address) return a compact
`Result`. Static configuration mistakes, such as selecting two MCUs or using
`#[ram]`, are compile errors.

## What is intentionally absent

- No heap, `alloc`, or dynamic dispatch.
- No scheduler, executor, or background task.
- No generic embedded HAL traits.
- No DAC, RTC, RNG, DMA, CAN, USB, or flash-writing API on these devices.
- No simulated pull-down or open-drain modes: the hardware does not have them.
- No runtime clock-tree configuration: AVR clock sources are fuse-selected.
