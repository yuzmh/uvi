# Features and support

## MCU selection

Exactly one MCU feature must be enabled for firmware:

| Feature       | Device                 |
| ------------- | ---------------------- |
| `atmega328p`  | ATmega328P             |
| `atmega328pb` | ATmega328PB            |
| `atmega2560`  | ATmega2560             |
| `atmega32u4`  | ATmega32U4             |
| `atmega16u4`  | ATmega16U4             |
| `atmega32u2`  | ATmega32U2, ATmega16U2 |
| `atmega1284p` | ATmega1284P            |
| `attiny85`    | ATtiny85               |
| `attiny84`    | ATtiny84               |
| `attiny88`    | ATtiny88               |

The selection is forwarded to `una-core`, `una-hal`, and `una-macros`. Selecting
more than one MCU feature on AVR is a compile error. Host builds with
`--all-features` do not compile architecture-specific modules and are used for
linting and documentation.

The ATmega16U4 uses `avr-device`'s ATmega32U4 PAC because the register map is
identical. The `atmega32u2` feature covers both the ATmega32U2 and the
ATmega16U2; the reported flash and EEPROM sizes follow `-C target-cpu`
(16 KiB/512 B for `atmega16u2`, 32 KiB/1 KiB for `atmega32u2`). The `-C target-cpu` value must match the
selected feature; see [Installation](install.md).

## Feature set

| Feature           | Default | Public API                                     |
| ----------------- | ------- | ---------------------------------------------- |
| `gpio`            | yes     | `Pin`, `Mode`, `pin!`                          |
| `delay`           | yes     | `delay`                                        |
| `clock`           | yes     | `Clock`                                        |
| `timer`           | no      | `Instant`, `Timer`, `HwTimer`                  |
| `uart`            | no      | `Uart` (interrupt-driven, buffered)            |
| `spi`             | no      | `Spi`, `SpiPins`, `SpiMode`                    |
| `i2c`             | no      | `I2c`                                          |
| `adc`             | no      | `Adc`                                          |
| `pwm`             | yes     | `Pwm`                                          |
| `eeprom`          | yes     | `Eeprom`                                       |
| `flash`           | no      | `Flash`                                        |
| `watchdog`        | yes     | `Watchdog`                                     |
| `power`           | yes     | `Power`, `SleepMode`, `Peripheral`             |
| `math`            | no      | `clamp`, `map`, `lerp`, ...                    |
| `pid`             | no      | `Pid`                                          |
| `filter`          | no      | `Ema`, `MovingAverage`, `Median`, `Hysteresis` |
| `ramp`            | no      | `Ramp`                                         |
| `button`          | no      | `Button`                                       |
| `encoder`         | no      | `Encoder`                                      |
| `stepper`         | no      | `Stepper`, `StepDir`                           |
| `tone`            | no      | `Tone`, `Note`, `midi`                         |
| `servo`           | no      | `Servo`                                        |
| `pin-ownership`   | yes     | `Pin::new` claims the pin                      |
| `uart-buffers-32` | no      | 32-byte UART buffers                           |

The default set is intentionally minimal: `gpio`, `delay`, `clock`, `pwm`,
`eeprom`, `watchdog`, `power`, and `pin-ownership`. The control helpers,
`math`, `pid`, `filter`, `ramp`, `button`, `encoder`, `stepper`, `tone`, and
`servo`, are opt-in. Unused drivers contribute no firmware because LTO removes
them, but opting in keeps the documented surface and build times small.

`timer` is opt-in because it reserves Timer0 as the millisecond time base.
`flash` is opt-in because writes and erases are unsafe and require boot-section
execution. `servo` is opt-in because it reserves Timer1 and is unavailable on the
ATtiny85. `pin-ownership` can be disabled to remove the pin bitmap, `Drop`
implementation and `PinInUse` checks. `uart-buffers-32` doubles the UART
buffers.

`HwTimer` is part of `timer`. On the ATtiny85 its counter is the 8-bit Timer1,
so `count()` stays in `0..=255`; on the other parts it is a 16-bit counter.

`uart`, `spi`, `i2c`, `adc`, and `pwm` imply `gpio`. The facade forwards those
implications so `Pin` remains available in a `--no-default-features` build.

Disabling default features produces a minimal core with units, errors, and
scheduling primitives.

## Feature availability

These features are available on all ten MCUs:

`gpio`, `delay`, `clock`, `timer`, `pwm`, `eeprom`, `flash`, `watchdog`,
`power`, `math`, `pid`, `filter`, `ramp`, `button`, `encoder`, `stepper`, and
`tone`. The default set is the universal subset listed above; the helpers are
opt-in but still portable.

The remaining features are restricted:

| Feature | Unavailable on                      |
| ------- | ----------------------------------- |
| `uart`  | ATtiny85, ATtiny84, ATtiny88        |
| `spi`   | ATtiny85, ATtiny84                  |
| `i2c`   | ATtiny85, ATtiny84, ATmega32U2/16U2 |
| `adc`   | ATmega32U2/16U2                     |
| `servo` | ATtiny85                            |

Enabling an unavailable feature is a compile error. The default set contains
only features available on every MCU, so an ATtiny or ATmega16U2/32U2 build
works without changing `default-features`. Add optional peripherals explicitly:

```toml
[dependencies]
una = {
    version = "0.1",
    features = ["attiny84", "timer", "flash"],
}
```

The ATmega32U2 compiles the `pwm` feature but maps no PWM pins. The `pwm!` macro
is therefore a compile error on that part, and `Pwm::new` returns
`Error::InvalidPin`.

## Device support matrix

| MCU         | UART           | SPI | I2C | ADC         | PWM               | EEPROM | Flash   | `HwTimer` |
| ----------- | -------------- | --- | --- | ----------- | ----------------- | ------ | ------- | --------- |
| ATmega328P  | USART0         | yes | yes | 6 channels  | timers 0..2       | 1 KiB  | 32 KiB  | yes       |
| ATmega328PB | USART0, USART1 | yes | yes | 6 channels  | timers 0..2       | 1 KiB  | 32 KiB  | yes       |
| ATmega2560  | USART0..3      | yes | yes | 16 channels | timers 0..5       | 4 KiB  | 256 KiB | yes       |
| ATmega32U4  | USART1         | yes | yes | 12 channels | timers 0, 1, 3, 4 | 1 KiB  | 32 KiB  | yes       |
| ATmega16U4  | USART1         | yes | yes | 12 channels | timers 0, 1, 3, 4 | 1 KiB  | 16 KiB  | yes       |
| ATmega32U2  | USART1         | yes | no  | no          | no pins mapped    | 1 KiB  | 32 KiB  | yes       |
| ATmega1284P | USART0, USART1 | yes | yes | 8 channels  | timers 0..3       | 4 KiB  | 128 KiB | yes       |
| ATtiny85    | no             | no  | no  | 4 channels  | timer 0           | 512 B  | 8 KiB   | no        |
| ATtiny84    | no             | no  | no  | 8 channels  | timers 0, 1       | 512 B  | 8 KiB   | yes       |
| ATtiny88    | no             | yes | yes | 8 channels  | timers 0, 1       | 512 B  | 8 KiB   | yes       |

Pin numbers and the pin associated with each peripheral are listed in
[GPIO](gpio.md).

## Unsupported hardware

No supported part has a DAC, real-time clock, hardware random-number generator,
DMA controller, or CAN controller. Those APIs are not emulated and are absent
from the compiled framework.

The ATmega32U4, ATmega16U4, ATmega32U2, and ATmega16U2 have a USB device
controller, but `una` does not provide a USB stack. The controller is reachable
only through `una::pac`.

The ATtiny85 and ATtiny84 provide a Universal Serial Interface (USI) rather than
SPI and TWI peripherals. The USI is not exposed.

## Errors

`Error` is a one-byte `repr(u8)` enum. Library code does not format, allocate, or
panic. Dynamic failures return `Result<T, Error>`. See [Errors](errors.md).

## Timing and validation

The Timer0 time base and `HwTimer` are covered by host tests for scheduling logic
and AVR compilation. `HwTimer` is absent on the ATtiny85 and `Servo` is
unavailable there. QEMU does
not model GPIO readback or Timer0/Timer2 compare interrupts accurately, so QEMU
verifies startup, UART, register programming, and API flow, not real-time
behaviour. Board-level timing requires physical hardware.

## See also

- [Installation](install.md)
- [Low-level HAL](hal.md)
- [API index](api.md)
