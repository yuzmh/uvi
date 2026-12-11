# Errors

## Synopsis

```rust
use una::{Error, Result};
```

`Error` is a compact, one-byte enum. `Result<T>` is
`core::result::Result<T, Error>`. Library code does not format, allocate, or
panic when it returns an error.

## Description

Every fallible operation returns `Result<T>`. The error value identifies the
failure class without carrying a message, allocation, or formatting state.
Invalid compile-time configuration is rejected by the compiler instead of
producing an error code.

## Variants

| Variant            | Meaning                                                   |
| ------------------ | --------------------------------------------------------- |
| `InvalidPin`       | The board pin number does not exist on the selected MCU.  |
| `PinInUse`         | Another handle currently owns the pin.                    |
| `UnsupportedMode`  | The requested pin mode is not available on the device.    |
| `InvalidBaud`      | The baud rate cannot be generated.                        |
| `InvalidFrequency` | The frequency is zero or outside the peripheral's range.  |
| `InvalidAddress`   | The bus or memory address is outside the valid range.     |
| `InvalidArgument`  | Another argument is invalid for the operation.            |
| `Conflict`         | The required hardware resource is already in use.         |
| `Busy`             | The peripheral cannot accept the operation yet.           |
| `Timeout`          | A bounded blocking operation expired.                     |
| `Overrun`          | A receive buffer overran before the value was read.       |
| `Framing`          | A received frame had an invalid stop bit.                 |
| `Parity`           | A received frame had an invalid parity bit.               |
| `Nack`             | An I2C device did not acknowledge a transfer.             |
| `OutOfRange`       | A memory or array index is outside the implemented range. |
| `Unsupported`      | The operation is not available on the selected hardware.  |
| `WouldBlock`       | A non-blocking operation would have to wait.              |

## Error sources

| Operation                 | Possible errors                                                 |
| ------------------------- | --------------------------------------------------------------- |
| `Pin::new`                | `InvalidPin`, `PinInUse`, `UnsupportedMode`                     |
| `Pin::mode`               | `UnsupportedMode`                                               |
| `Uart::new`               | `InvalidArgument`, `InvalidBaud`                                |
| `Uart::baud`              | `InvalidBaud`                                                   |
| `Uart::read` / `try_read` | `Overrun`, `Framing`, `Parity`, `WouldBlock`                    |
| `Spi::new` / `freq`       | `InvalidArgument`, `InvalidFrequency`                           |
| `I2c::new` / `freq`       | `InvalidArgument`, `InvalidFrequency`                           |
| `I2c` transfers           | `InvalidAddress`, `Nack`, `Busy`, `Timeout`                     |
| `Adc::new`                | `InvalidPin`, `UnsupportedMode`                                 |
| `Pwm::new`                | `InvalidPin`, `InvalidFrequency`, `Conflict`, `UnsupportedMode` |
| `Pwm::freq`               | `InvalidFrequency`, `Conflict`                                  |
| `Eeprom`                  | `OutOfRange`, `Timeout`                                         |
| `Flash`                   | `OutOfRange`, `InvalidArgument`, `Unsupported`                  |
| `Watchdog`                | `InvalidArgument`                                               |
| `HwTimer::new`            | `Conflict`                                                      |
| `HwTimer::freq`           | `InvalidFrequency`                                              |
| `Servo::new`              | `InvalidPin`, `Conflict`, `UnsupportedMode`, `Unsupported`      |
| `Servo::write_us`         | `OutOfRange`                                                    |
| `Servo::write_degrees`    | `OutOfRange`                                                    |
| `Servo::set_range`        | `InvalidArgument`                                               |
| `ButtonPin::new`          | `PinInUse`, `UnsupportedMode`                                   |
| `EncoderPins::new`        | `PinInUse`, `UnsupportedMode`                                   |
| `Stepper::new`            | `PinInUse`, `UnsupportedMode`                                   |
| `StepDir::new`            | `PinInUse`, `UnsupportedMode`                                   |
| `Tone::new`               | `PinInUse`, `UnsupportedMode`                                   |

## Example

```rust
use una::{Error, Mode, Pin, Result};

fn configure_led() -> Result<Pin> {
    match Pin::new(13, Mode::Output) {
        Ok(pin) => Ok(pin),
        Err(Error::PinInUse) => Err(Error::PinInUse),
        Err(error) => Err(error),
    }
}
```

## Notes

- Compare variants directly; do not rely on numeric discriminants.
- `Error` is `Copy`, `Clone`, `Debug`, `Eq`, and `PartialEq`.
- The default build has no textual error formatting.
- Unsupported hardware capabilities are usually absent from the API, not
  represented by an error. `Unsupported` and `UnsupportedMode` cover runtime
  requests on hardware that cannot implement them.

## See also

- [Concepts](concepts.md)
- [GPIO](gpio.md)
- [Features and support](features.md)
