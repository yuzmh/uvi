# API index

## Facade

```rust
use una::{
    Adc, Baud, Button, ButtonPin, Bytes, Clock, Current, Direction, Eeprom,
    ElectricPower, Ema, Encoder, EncoderPins, Error, Flash, Frequency,
    HwTimer, Hysteresis, I2c, Instant, Median, Mode, MovingAverage, Note,
    Percent, Peripheral, Pid, Pin, Power, Pwm, Ramp, Result, Servo,
    SERVO_CHANNELS, SleepMode, Slew, Spi, SpiMode, SpiPins, StepDir, Stepper,
    Time, Timer, Tone, Units, Uart, Voltage, Watchdog, midi,
};
```

Macros:

```rust
use una::{
    adc, i2c, irq, main, pin, pin_alias, pins, pwm, ram, setup, spi, trap,
    try_pin, try_pins, update, uart,
};
```

Modules:

```rust
use una::{irq, pac};
```

## Core paths

| Type / item                                       | Path                 |
| ------------------------------------------------- | -------------------- |
| `Pin`, `Mode`                                     | `una_core::gpio`     |
| `delay`                                           | `una_core::delay`    |
| `Clock`                                           | `una_core::clock`    |
| `Instant`, `Timer`, `HwTimer`                     | `una_core::timer`    |
| `Uart`, `RX_CAPACITY`, `TX_CAPACITY`              | `una_core::uart`     |
| `StaticPin`                                       | `una_core::gpio`     |
| `Spi`, `SpiPins`, `SpiMode`                       | `una_core::spi`      |
| `I2c`                                             | `una_core::i2c`      |
| `Adc`                                             | `una_core::adc`      |
| `Pwm`                                             | `una_core::pwm`      |
| `Eeprom`                                          | `una_core::eeprom`   |
| `Flash`                                           | `una_core::flash`    |
| `Watchdog`                                        | `una_core::watchdog` |
| `Power`, `SleepMode`, `Peripheral`                | `una_core::power`    |
| `Pid`                                             | `una_core::pid`      |
| `Ema`, `MovingAverage`, `Median`, `Hysteresis`    | `una_core::filter`   |
| `Ramp`, `Slew`                                    | `una_core::ramp`     |
| `Button`, `ButtonPin`                             | `una_core::button`   |
| `Encoder`, `EncoderPins`, `Direction`             | `una_core::encoder`  |
| `Stepper`, `StepDir`                              | `una_core::stepper`  |
| `Tone`, `Note`, `midi`                            | `una_core::tone`     |
| `Servo`, `SERVO_CHANNELS`                         | `una_core::servo`    |
| `clamp`, `map`, `lerp`, ...                       | `una_core::math`     |
| `Time`, `Frequency`, `Baud`                       | `una_core::units`    |
| `Voltage`, `Current`, `Power`, `Percent`, `Bytes` | `una_core::units`    |
| `Units`                                           | `una_core::units`    |
| `Error`, `Result`                                 | `una_core`           |
| `Schedule`                                        | `una_core`           |

## HAL paths

| Module     | Path                   |
| ---------- | ---------------------- |
| GPIO       | `una_hal::gpio`        |
| Clock      | `una_hal::clock`       |
| Delay      | `una_hal::delay`       |
| Timer      | `una_hal::timer`       |
| UART       | `una_hal::uart`        |
| SPI        | `una_hal::spi`         |
| I2C        | `una_hal::i2c`         |
| ADC        | `una_hal::adc`         |
| PWM        | `una_hal::pwm`         |
| Servo      | `una_hal::servo`       |
| Timers     | `una_hal::timer_alloc` |
| EEPROM     | `una_hal::eeprom`      |
| Flash      | `una_hal::flash`       |
| Watchdog   | `una_hal::watchdog`    |
| Power      | `una_hal::power`       |
| Interrupts | `una_hal::irq`         |
| PAC        | `una_hal::pac::device` |

## Feature map

| Feature    | Enables                                              |
| ---------- | ---------------------------------------------------- |
| `gpio`     | `Pin`, `Mode`, `pin!`                                |
| `delay`    | `delay`                                              |
| `clock`    | `Clock`                                              |
| `timer`    | `Instant`, `Timer`, `HwTimer` (8-bit on ATtiny85)    |
| `uart`     | `Uart`, `RX_CAPACITY`, `TX_CAPACITY`, implies `gpio` |
| `spi`      | `Spi`, `SpiPins`, `SpiMode`, implies `gpio`          |
| `i2c`      | `I2c`, implies `gpio`                                |
| `adc`      | `Adc`, implies `gpio`                                |
| `pwm`      | `Pwm`, implies `gpio`                                |
| `eeprom`   | `Eeprom`                                             |
| `flash`    | `Flash`                                              |
| `watchdog` | `Watchdog`                                           |
| `power`    | `Power`, `SleepMode`, `Peripheral`                   |
| `math`     | `clamp`, `map`, `lerp`, `wrap`, ...                  |
| `pid`      | `Pid`                                                |
| `filter`   | `Ema`, `MovingAverage`, `Median`, `Hysteresis`       |
| `ramp`     | `Ramp`, `Slew`                                       |
| `button`   | `Button`, `ButtonPin` (implies `gpio`)               |
| `encoder`  | `Encoder`, `EncoderPins` (implies `gpio`)            |
| `stepper`  | `Stepper`, `StepDir` (implies `gpio`, `delay`)       |
| `tone`     | `Tone`, `Note`, `midi` (implies `gpio`, `delay`)     |
| `servo`    | `Servo` (implies `gpio`, `timer`)                    |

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
| `#[setup]`     | `__una_setup`                       |
| `#[update]`    | `__una_update` plus `.init9` `main` |
| `#[main]`      | `.init9` `main`                     |
| `#[irq(NAME)]` | `__vector_N` wrapper                |
| `#[trap]`      | compile error                       |
| `#[ram]`       | compile error                       |
| `pin!`         | compile-time checked `Pin`          |

## Rustdoc

The generated crate documentation is the definitive signature reference:

```sh
cargo doc --workspace --no-deps
```

Open `target/doc/una/index.html` for the facade and follow the `una-core` and
`una-hal` links for implementation-level APIs.
