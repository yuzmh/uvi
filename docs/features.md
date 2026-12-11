# Features and support

## MCU selection

Exactly one MCU feature must be enabled for firmware:

| Feature | Device |
| --- | --- |
| `atmega328p` | ATmega328P |
| `atmega2560` | ATmega2560 |
| `atmega32u4` | ATmega32U4 |

The selection is forwarded to `una-core`, `una-hal`, and `una-macros`. Selecting
more than one MCU feature on AVR is a compile error. Host builds with
`--all-features` do not compile architecture-specific modules and are used for
linting and documentation.

## Feature set

| Feature | Default | Public API |
| --- | --- | --- |
| `gpio` | yes | `Pin`, `Mode`, `pin!` |
| `delay` | yes | `delay` |
| `clock` | yes | `Clock` |
| `timer` | no | `Instant`, `Timer`, `HwTimer` |
| `uart` | yes | `Uart` |
| `spi` | yes | `Spi`, `SpiPins`, `SpiMode` |
| `i2c` | yes | `I2c` |
| `adc` | yes | `Adc` |
| `pwm` | yes | `Pwm` |
| `eeprom` | yes | `Eeprom` |
| `flash` | no | `Flash` |
| `watchdog` | yes | `Watchdog` |
| `power` | yes | `Power`, `SleepMode`, `Peripheral` |

`timer` is opt-in because it reserves Timer0 as the millisecond time base.
`flash` is opt-in because writes and erases are unsafe and require boot-section
execution.

`uart`, `spi`, `i2c`, `adc`, and `pwm` imply `gpio`. The facade forwards those
implications so `Pin` remains available in a `--no-default-features` build.

Disabling default features produces a minimal core with units, errors, and
scheduling primitives.

## Device support matrix

| Capability | ATmega328P | ATmega2560 | ATmega32U4 |
| --- | --- | --- | --- |
| GPIO | yes | yes | yes |
| UART | USART0 | USART0..3 | USART1 |
| SPI | master | master | master |
| I2C | master | master | master |
| ADC | 6 channels | 16 channels | up to 12 channels |
| PWM | timers 0..2 | timers 0..5 | timers 0,1,3,4 |
| EEPROM | 1 KiB | 4 KiB | 1 KiB |
| Flash | 32 KiB | 256 KiB | 32 KiB |
| Watchdog | yes | yes | yes |
| Sleep/power reduction | yes | yes | yes |

## Unsupported hardware

The ATmega328P and ATmega2560 have no DAC, RTC, hardware RNG, DMA controller,
CAN controller, or USB controller. Those APIs are not emulated and are absent
from the compiled framework.

The ATmega32U4 has a USB device controller, but `una` does not provide a USB
stack. The controller is reachable only through `una::pac`.

## Errors

`Error` is a one-byte `repr(u8)` enum. Library code does not format, allocate, or
panic. Dynamic failures return `Result<T, Error>`. See [Errors](errors.md).

## Timing and validation

The Timer0 time base and `HwTimer` are covered by host tests for scheduling logic
and AVR compilation. QEMU does not model GPIO readback or Timer0/Timer2 compare
interrupts accurately, so QEMU verifies startup, UART, register programming, and
API flow, not real-time behaviour. Board-level timing requires physical
hardware.

## See also

- [Installation](install.md)
- [Low-level HAL](hal.md)
- [API index](api.md)
