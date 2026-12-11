# Low-level HAL

## Overview

`una-hal` is the raw register layer. Its functions use plain integers, booleans,
and small handles. It performs no ownership policy, unit conversion, or
error formatting. Drivers in `una-core` build the public API on top of it.

The HAL is architecture-gated and feature-gated. On AVR, the selected PAC is the
`avr-device` module for the chosen MCU. The ATmega16U4 uses
`avr_device::atmega32u4` because the register map is identical.

## Modules

| Module        | Feature    | Purpose                                                      |
| ------------- | ---------- | ------------------------------------------------------------ |
| `clock`       | always     | CPU frequency constants                                      |
| `delay`       | `delay`    | Busy-wait microseconds                                       |
| `timer`       | `timer`    | Timer0 millisecond source and Timer1 counter where available |
| `gpio`        | `gpio`     | Raw pin configuration and pin map                            |
| `uart`        | `uart`     | USART register operations                                    |
| `spi`         | `spi`      | SPI register operations                                      |
| `i2c`         | `i2c`      | TWI register operations                                      |
| `adc`         | `adc`      | ADC register operations                                      |
| `pwm`         | `pwm`      | Timer/PWM register operations                                |
| `eeprom`      | `eeprom`   | EEPROM register operations                                   |
| `flash`       | `flash`    | Program-memory operations                                    |
| `watchdog`    | `watchdog` | Watchdog register operations                                 |
| `power`       | `power`    | Sleep and power-reduction operations                         |
| `servo`       | `servo`    | Timer1 CTC frame and pulse compare registers                 |
| `timer_alloc` | always     | Cooperative claim of timer/counter blocks                    |
| `irq`         | always     | Global interrupt control                                     |
| `pac`         | always     | Selected PAC re-export                                       |

## Helpers

| Function                      | Description               |
| ----------------------------- | ------------------------- |
| `chip_name() -> &'static str` | Name of the selected MCU. |

## `clock`

| Item                     | Description                 |
| ------------------------ | --------------------------- |
| `CPU_HZ: u32`            | Build-time CPU frequency.   |
| `cpu_hz() -> u32`        | Returns `CPU_HZ`.           |
| `cycles_per_us() -> u32` | CPU cycles per microsecond. |

## `delay`

```rust
pub fn delay_us(us: u32)
```

Busy-waits for at least the requested microseconds. The request is chunked to
avoid cycle-counter overflow.

## `timer`

| Function                               | Description                                     |
| -------------------------------------- | ----------------------------------------------- |
| `init()`                               | Configures Timer0 once.                         |
| `millis() -> u32`                      | Reads the wrapping millisecond counter.         |
| `hw_new()`                             | Stops Timer1 and clears its counter.            |
| `hw_set_freq(hz) -> Option<(u8, u32)>` | Returns clock-select bits and actual frequency. |
| `hw_start(clock_select)`               | Connects Timer1.                                |
| `hw_stop()`                            | Disconnects Timer1.                             |
| `hw_reset()`                           | Clears Timer1.                                  |
| `hw_count() -> u16`                    | Reads Timer1 atomically.                        |

The Timer0 ISR is exported as `__vector_14`, `__vector_21`, or the 32U4 vector
depending on the selected device. A `#[used]` reference keeps the entry point
alive through LTO.

## `gpio`

### Types

```rust
pub struct Pin {
    pub port: u16,
    pub mask: u8,
    pub number: u8,
}

pub enum Config {
    Input,
    Output,
    InputPullup,
    InputPulldown,
    Analog,
    OutputOpenDrain,
    OutputOpenDrainPullup,
}
```

`port` is the `PINx` base on classic AVR. `mask` is the one-hot bit.
`number` is the board pin number.

### Functions

| Function                         | Description                                    |
| -------------------------------- | ---------------------------------------------- |
| `PIN_COUNT`                      | Number of board pins.                          |
| `map(number) -> Option<Pin>`     | Maps a board pin to a register handle.         |
| `configure(pin, Config) -> bool` | Applies a configuration; false if unsupported. |
| `release(pin, pullup)`           | Releases an open-drain pin.                    |
| `drive_low(pin)`                 | Drives an open-drain pin low.                  |
| `write_pin(pin, high)`           | Sets a push-pull level.                        |
| `read_pin(pin) -> bool`          | Reads `PINx`.                                  |
| `is_output(pin) -> bool`         | Reads the direction bit.                       |
| `toggle(pin)`                    | Writes the `PINx` toggle register.             |

All pin functions except `map` are unsafe: the caller must own the pin and
ensure no other driver touches its port.

## `uart`

The low-level USART layer is addressed by the register block base returned by
`base(id)`. The high-level driver resolves the id once, so the hot receive and
transmit paths do not repeat a device lookup.

| Item                                       | Description                           |
| ------------------------------------------ | ------------------------------------- |
| `RX_COMPLETE`                              | RX complete status bit.               |
| `TX_COMPLETE`                              | TX complete status bit.               |
| `DATA_EMPTY`                               | Data-register-empty status bit.       |
| `FRAME_ERROR`                              | Framing-error bit.                    |
| `DATA_OVERRUN`                             | Overrun bit.                          |
| `PARITY_ERROR`                             | Parity-error bit.                     |
| `count() -> u8`                            | Number of USART instances.            |
| `pins(id) -> Option<(u8, u8)>`             | TX/RX board pins.                     |
| `base(id) -> Option<u16>`                  | Register block base.                  |
| `init(base, ubrr) -> bool`                 | Configures 8N1 and enables TX/RX.     |
| `set_baud(base, ubrr) -> bool`             | Updates the divisor.                  |
| `enable_rx_interrupt(base, bool)`          | Controls `RXCIE`.                     |
| `enable_tx_interrupt(base, bool)`          | Controls `UDRIE`.                     |
| `tx_ready(base) -> bool`                   | Data register empty.                  |
| `write_now(base, byte)`                    | Writes without waiting.               |
| `read_frame_now(base) -> Option<(u8, u8)>` | Status and data, no critical section. |
| `flush(base)`                              | Waits for TX complete and clears it.  |
| `disable(base)`                            | Disables TX/RX.                       |

## `spi`

| Function                 | Description                            |
| ------------------------ | -------------------------------------- |
| `init(spr, double)`      | Master mode, MSB-first, initial clock. |
| `set_clock(spr, double)` | Updates clock bits.                    |
| `set_mode(cpol, cpha)`   | Updates polarity/phase.                |
| `transfer(byte) -> u8`   | Blocking exchange.                     |
| `disable()`              | Disables SPI.                          |

## `i2c`

| Item                                   | Description              |
| -------------------------------------- | ------------------------ |
| `STATUS_*` constants                   | Raw TWI status values.   |
| `init(twbr, prescaler)`                | Enables TWI.             |
| `disable()`                            | Disables TWI.            |
| `start(repeated) -> u8`                | START/repeated START.    |
| `stop()`                               | STOP.                    |
| `send_address(address, reading) -> u8` | SLA+R/W.                 |
| `send_byte(byte) -> u8`                | Data write.              |
| `receive_byte(ack) -> u8`              | Data read.               |
| `data() -> u8`                         | Reads the data register. |

`STATUS_TIMEOUT` (`0xFF`) marks a bounded wait that expired.

## `adc`

| Function                 | Description                                |
| ------------------------ | ------------------------------------------ |
| `map(pin) -> Option<u8>` | Board pin to channel.                      |
| `init()`                 | Enable ADC, AVcc, /128.                    |
| `select(channel)`        | Select MUX and disable the digital buffer. |
| `disable()`              | Power down.                                |
| `read() -> u16`          | Blocking conversion.                       |

## `pwm`

| Function                               | Description                     |
| -------------------------------------- | ------------------------------- |
| `map(pin) -> Option<(timer, channel)>` | Board pin to timer/channel.     |
| `is_wide(timer) -> bool`               | True for 16-bit timers.         |
| `configure(timer, clock_select, top)`  | Programs the timer.             |
| `set_duty(timer, channel, value)`      | Writes a compare register.      |
| `set_com(timer, channel, enabled)`     | Connects or disconnects output. |
| `stop(timer)`                          | Stops the timer.                |

## `eeprom`

| Function                | Description         |
| ----------------------- | ------------------- |
| `capacity() -> u16`     | Device EEPROM size. |
| `ready() -> bool`       | Controller idle.    |
| `wait_ready() -> bool`  | Bounded wait.       |
| `read(address) -> u8`   | Byte read.          |
| `write(address, value)` | Byte erase/write.   |

## `flash`

| Function                                                     | Description        |
| ------------------------------------------------------------ | ------------------ |
| `capacity() -> u32`                                          | Device flash size. |
| `page_size() -> u16`                                         | Page size.         |
| `read(address) -> u8`                                        | LPM/ELPM read.     |
| `unsafe erase_page(address)`                                 | SPM page erase.    |
| `unsafe write_page<const N: usize>(address, data: &[u8; N])` | SPM page write.    |

## `watchdog`

| Item                  | Description                    |
| --------------------- | ------------------------------ |
| `WDE`, `WDCE`, `WDIE` | Register bits.                 |
| `read() -> u8`        | Reads `WDTCSR`.                |
| `config(bits)`        | Timed configuration write.     |
| `set(bits)`           | Timed write preserving `WDIE`. |
| `feed()`              | Executes `WDR`.                |

## `power`

| Function                 | Description                             |
| ------------------------ | --------------------------------------- |
| `sleep(mode)`            | Sets `SMCR` and executes `SLEEP`.       |
| `set_pr0(mask, enabled)` | Updates `PRR0`.                         |
| `set_pr1(mask, enabled)` | Updates `PRR1` on devices that have it. |

## `irq`

| Function                | Description                              |
| ----------------------- | ---------------------------------------- |
| `enable()`              | `SEI`.                                   |
| `disable()`             | `CLI`.                                   |
| `are_enabled() -> bool` | Reads the I bit.                         |
| `free(body)`            | Critical section with state restoration. |

## `pac`

`una_hal::pac::device` is the selected `avr-device` module. The facade exposes
it as `una::pac`.

## Safety

The HAL does not enforce ownership. Every raw function documents its safety
requirement. High-level drivers are responsible for keeping access exclusive
and for using `irq::free` around multi-byte or read-modify-write operations.

## See also

- [Concepts](concepts.md)
- [API index](api.md)
- [Features and support](features.md)
