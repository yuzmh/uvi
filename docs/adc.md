# ADC

## Synopsis

```rust
use uvi::{Adc, Mode, Pin};

let pin = Pin::new(14, Mode::Analog)?;
let mut adc = Adc::new(pin)?;
let sample = adc.read();
```

## Description

`Adc` is a single-ended analog input. It takes ownership of one analog-capable
pin, disables its digital input buffer, and configures the converter for AVcc
reference, right-adjusted 10-bit results, and a /128 clock prescaler. Both a
simple blocking read and a start/poll sequence are available.

## Methods

| Method                              | Description                                        |
| ----------------------------------- | -------------------------------------------------- |
| `Adc::new(pin: Pin) -> Result<Adc>` | Claims an analog pin and enables the converter.    |
| `read() -> u16`                     | Starts a conversion and blocks until it completes. |
| `start()`                           | Starts a conversion and returns immediately.       |
| `is_ready() -> bool`                | Returns `true` when the conversion is finished.    |
| `read_started() -> Option<u16>`     | Reads a finished sample, or `None` while busy.     |
| `resolution() -> u8`                | Returns 10.                                        |

`Adc::new` runs one dummy conversion so the first real read is valid.

## Channel map

| Device                 | Board pins         | ADC channels                           |
| ---------------------- | ------------------ | -------------------------------------- |
| ATmega328P             | 14..=19            | ADC0..ADC5                             |
| ATmega328PB            | 14..=19            | ADC0..ADC5                             |
| ATmega2560             | 54..=61            | ADC0..ADC7                             |
| ATmega2560             | 62..=69            | ADC8..ADC15                            |
| ATmega32U4, ATmega16U4 | 18..=23            | ADC7, ADC6, ADC5, ADC4, ADC1, ADC0     |
| ATmega32U4, ATmega16U4 | 4, 6, 8, 9, 10, 12 | ADC8, ADC10, ADC11, ADC12, ADC13, ADC9 |
| ATmega1284P            | 0..=7              | ADC0..ADC7                             |
| ATtiny85               | 5, 2, 4, 3         | ADC0, ADC1, ADC2, ADC3                 |
| ATtiny84               | 0..=7              | ADC0..ADC7                             |
| ATtiny88               | 16..=23            | ADC0..ADC7                             |

The ATmega32U2 and ATmega16U2 have no ADC and do not provide the `adc` feature.

The pin must be analog-capable. Other pins return `Error::InvalidPin`.

## Result

`read` returns a right-adjusted value in `0..=1023`:

```text
voltage = ADC / 1023 * AVcc
```

The driver assumes a stable AVcc supply, typically 5 V or 3.3 V. There is no
internal reference or gain configuration API.

## Example

```rust
use uvi::{Adc, Mode, Pin};

fn read_a0() -> uvi::Result<u16> {
    let pin = Pin::new(14, Mode::Analog)?;
    let mut adc = Adc::new(pin)?;
    Ok(adc.read())
}
```

## Non-blocking reads

```rust
adc.start();

if let Some(sample) = adc.read_started() {
    process(sample);
}
```

A conversion takes about 100 µs at 16 MHz. Starting it and polling later leaves
the CPU free for the rest of the control loop.

## Notes

- Blocking conversion, approximately 13 ADC clock cycles.
- Not reentrant; do not call `read` from an interrupt handler while the main
  program may also convert.
- The digital input buffer remains disabled for the lifetime of `Adc`.
- The ADC is not powered down when `Adc` is dropped, because it may be shared by
  other handles in future configurations.

## See also

- [GPIO](gpio.md)
- [PWM](pwm.md)
- [Errors](errors.md)
