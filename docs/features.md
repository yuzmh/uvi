# Features and support

## MCU selection

Exactly one MCU feature must be enabled for firmware:

| Feature | Device |
| --- | --- |
| `atmega328p` | ATmega328P |
| `atmega2560` | ATmega2560 |

Both features enabled on AVR is a compile error. A host build with
`--all-features` does not compile architecture-specific modules and is used for
documentation and linting.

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
`flash` is opt-in because write and erase are unsafe and require boot-section
execution. Disabling default features produces a minimal core.

## Peripheral support

| Capability | ATmega328P | ATmega2560 |
| --- | --- | --- |
| GPIO | yes | yes |
| UART | USART0 | USART0..3 |
| SPI | master | master |
| I2C | master | master |
| ADC | 6 channels | 16 channels |
| PWM | timers 0..2 | timers 0..5 |
| EEPROM | 1 KiB | 4 KiB |
| Flash | 32 KiB | 256 KiB |
| Watchdog | yes | yes |
| Sleep/power reduction | yes | yes |
| DAC, RTC, RNG, DMA, CAN, USB | no | no |

Unsupported hardware is not emulated. On the ATmega328P and ATmega2560 there is
no DAC, RTC, hardware RNG, DMA controller, CAN controller, or USB controller,
so those APIs are absent from the compiled framework.

## Error model

`Error` is a one-byte `repr(u8)` enum. Library code does not format, allocate,
or panic. Dynamic failures return `Result<T, Error>`.

Common variants include `InvalidPin`, `PinInUse`, `UnsupportedMode`,
`InvalidBaud`, `InvalidFrequency`, `InvalidAddress`, `Conflict`, `Timeout`,
`Nack`, `OutOfRange`, and `WouldBlock`.

## Timing and validation

The Timer0 time base and HwTimer are covered by host tests for scheduling logic
and by AVR compilation. QEMU does not model GPIO readback or Timer0/Timer2
compare interrupts accurately, so QEMU output verifies startup, UART, register
programming, and API flow, not real-time hardware behaviour. Board-level timing
requires physical hardware.
