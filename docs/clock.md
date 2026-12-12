# Clock

## Synopsis

```rust
use uvi::Clock;

let cpu = Clock::cpu();
let bus = Clock::bus();
let cycles = Clock::cycles_per_us();
```

## Description

`Clock` exposes the compile-time CPU and bus frequency. AVR clock sources are
selected by fuses and are fixed at run time.

The frequency is read from the `UVI_F_CPU` environment variable at build time
and defaults to 16 MHz. It is used by delays, baud-rate calculations, SPI/I2C
divisors, and timer configuration.

## Methods

| Method                          | Description                 |
| ------------------------------- | --------------------------- |
| `Clock::cpu() -> Frequency`     | CPU clock.                  |
| `Clock::bus() -> Frequency`     | Peripheral bus clock.       |
| `Clock::cycles_per_us() -> u32` | CPU cycles per microsecond. |

On AVR, `bus()` equals `cpu()`.

## Build-time configuration

```sh
UVI_F_CPU=8000000 cargo build --release
```

The value must match the fused clock. A mismatch invalidates every timing
calculation in the firmware.

## Notes

- There is no runtime clock-tree API.
- AVR clock prescalers can be changed through `CLKPR`, but `uvi` does not expose
  this because it would invalidate the compile-time frequency used by other
  drivers.
- The default is 16 MHz, matching the common Arduino Uno, Mega 2560, and
  Leonardo configurations.

## See also

- [Installation](install.md)
- [Time](time.md)
- [UART](uart.md)
