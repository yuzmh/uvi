# API index

## Facade

```rust
use uvi::{
    Adc, Baud, Button, Bytes, Clock, Current, Eeprom,
    ElectricPower, Ema, Encoder, Error, Flash, Frequency,
    HwTimer, Hysteresis, I2c, Instant, Median, Mode, MovingAverage, Note,
    InputPin, OutputPin, Percent, Peripheral, Pid, Pin, Power, Pwm, PwmTone, Ramp,
    Result, Servo, SERVO_CHANNELS, SleepMode, Spi, SpiMode, StaticPin, StepDir,
    Stepper, Time, Timer, Tone, Units, Uart, Voltage, Watchdog, midi,
};
```

Macros:

```rust
use uvi::{
    adc, i2c, irq, main, pin, pins, pwm, ram, setup, spi, trap, update, uart,
};
```

Modules:

```rust
use uvi::{irq, pac};
```

## Core paths

| Type / item                                       | Path                 |
| ------------------------------------------------- | -------------------- |
| `Pin`, `InputPin`, `OutputPin`, `Mode`            | `uvi_core::gpio`     |
| `delay`                                           | `uvi_core::delay`    |
| `Clock`                                           | `uvi_core::clock`    |
| `Instant`, `Timer`, `HwTimer`                     | `uvi_core::timer`    |
| `Uart<RX, TX>`                                    | `uvi_core::uart`     |
| `StaticPin`                                       | `uvi_core::gpio`     |
| `Spi`, `SpiMode`                                  | `uvi_core::spi`      |
| `I2c`                                             | `uvi_core::i2c`      |
| `Adc`                                             | `uvi_core::adc`      |
| `Pwm`                                             | `uvi_core::pwm`      |
| `Eeprom`                                          | `uvi_core::eeprom`   |
| `Flash`                                           | `uvi_core::flash`    |
| `Watchdog`                                        | `uvi_core::watchdog` |
| `Power`, `SleepMode`, `Peripheral`                | `uvi_core::power`    |
| `Pid`                                             | `uvi_core::pid`      |
| `Ema`, `MovingAverage`, `Median`, `Hysteresis`    | `uvi_core::filter`   |
| `Ramp`                                            | `uvi_core::ramp`     |
| `Button`                                          | `uvi_core::button`   |
| `Encoder`                                         | `uvi_core::encoder`  |
| `Stepper`, `StepDir`                              | `uvi_core::stepper`  |
| `Tone`, `PwmTone`, `Note`, `midi`                 | `uvi_core::tone`     |
| `Servo`, `SERVO_CHANNELS`                         | `uvi_core::servo`    |
| `Time`, `Frequency`, `Baud`                       | `uvi_core::units`    |
| `Voltage`, `Current`, `Power`, `Percent`, `Bytes` | `uvi_core::units`    |
| `Units`                                           | `uvi_core::units`    |
| `Error`, `Result`                                 | `uvi_core`           |
| `Schedule`                                        | `uvi_core`           |

## HAL paths

| Module     | Path                   |
| ---------- | ---------------------- |
| GPIO       | `uvi_hal::gpio`        |
| Clock      | `uvi_hal::clock`       |
| Delay      | `uvi_hal::delay`       |
| Timer      | `uvi_hal::timer`       |
| UART       | `uvi_hal::uart`        |
| SPI        | `uvi_hal::spi`         |
| I2C        | `uvi_hal::i2c`         |
| ADC        | `uvi_hal::adc`         |
| PWM        | `uvi_hal::pwm`         |
| Servo      | `uvi_hal::servo`       |
| Timers     | `uvi_hal::timers`      |
| EEPROM     | `uvi_hal::eeprom`      |
| Flash      | `uvi_hal::flash`       |
| Watchdog   | `uvi_hal::watchdog`    |
| Power      | `uvi_hal::power`       |
| Interrupts | `uvi_hal::irq`         |
| PAC        | `uvi_hal::pac::device` |

## Feature map

| Feature         | Enables                                                            |
| --------------- | ------------------------------------------------------------------ |
| `gpio`          | `Pin`, `StaticPin`, `InputPin`, `OutputPin`, `Mode`                |
| `delay`         | `delay`                                                            |
| `clock`         | `Clock`                                                            |
| `timer`         | `Instant`, `Timer`, `HwTimer` (8-bit on ATtiny85)                  |
| `uart`          | `Uart<RX, TX>`, implies `gpio`                                     |
| `spi`           | `Spi`, `SpiMode`, implies `gpio`                                   |
| `i2c`           | `I2c`, implies `gpio`                                              |
| `adc`           | `Adc`, implies `gpio`                                              |
| `pwm`           | `Pwm`, implies `gpio`                                              |
| `eeprom`        | `Eeprom`                                                           |
| `flash`         | `Flash`                                                            |
| `watchdog`      | `Watchdog`                                                         |
| `power`         | `Power`, `SleepMode`, `Peripheral`                                 |
| `pid`           | `Pid`                                                              |
| `filter`        | `Ema`, `MovingAverage`, `Median`, `Hysteresis`                     |
| `ramp`          | `Ramp`                                                             |
| `button`        | `Button`                                                           |
| `encoder`       | `Encoder`                                                          |
| `stepper`       | `Stepper`, `StepDir` (implies `gpio`, `delay`, `pwm`)              |
| `tone`          | `Tone`, `PwmTone`, `Note`, `midi` (implies `gpio`, `delay`, `pwm`) |
| `servo`         | `Servo` (implies `gpio`)                                           |
| `pin-ownership` | Runtime registry that rejects a duplicate pin claim                |

## MCU features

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

Exactly one is required for firmware. Feature availability differs per part; see
[Features and support](features.md).

## Entry macros

| Macro          | Output                              |
| -------------- | ----------------------------------- |
| `#[setup]`     | `__uvi_setup`                       |
| `#[update]`    | `__uvi_update` plus `.init9` `main` |
| `#[main]`      | `.init9` `main`                     |
| `#[irq(NAME)]` | `__vector_N` wrapper                |
| `#[trap]`      | compile error                       |
| `#[ram]`       | compile error                       |
| `pin!`         | compile-time checked `StaticPin`    |

## Rustdoc

The generated crate documentation is the definitive signature reference:

```sh
cargo doc --workspace --no-deps
```

Open `target/doc/uvi/index.html` for the facade and follow the `uvi-core` and
`uvi-hal` links for implementation-level APIs.
