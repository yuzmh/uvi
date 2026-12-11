# Units

## Synopsis

`una` represents physical quantities as compact integer newtypes. No floating
point is required. All conversions saturate instead of overflowing.

```rust
use una::Units;

let period = 500.ms();
let rate = 115_200.baud();
let voltage = 3_300.mv();
let duty = 50.percent();
```

## Description

The `Units` trait is implemented for `u32`. It attaches a unit to an integer
literal or a `u32` value. The resulting types are `Copy`, `Debug`, `Default`,
`Eq`, `Ord`, and `PartialEq`.

The facade re-exports `Time`, `Frequency`, `Baud`, `Voltage`, `Current`,
`ElectricPower`, `Percent`, `Bytes`, and `Units`. The electrical power type is
renamed to `ElectricPower` in `una` to avoid a collision with the `Power`
peripheral type.

## Time

`Time` stores whole microseconds in a `u32`. The range is 0 to 4,294,967,295
microseconds, about 71 minutes.

### Constructors

| Method                 | Unit                     |
| ---------------------- | ------------------------ |
| `Time::from_ns(u32)`   | nanoseconds, rounded up  |
| `Time::from_us(u32)`   | microseconds             |
| `Time::from_ms(u32)`   | milliseconds, saturating |
| `Time::from_secs(u32)` | seconds, saturating      |

### Accessors

| Method                  | Result                           |
| ----------------------- | -------------------------------- |
| `as_us()`               | whole microseconds               |
| `as_ms()`               | whole milliseconds, rounded down |
| `as_secs()`             | whole seconds, rounded down      |
| `as_ns()`               | nanoseconds, saturating          |
| `is_zero()`             | `true` for zero                  |
| `min(other)`            | smaller duration                 |
| `max(other)`            | larger duration                  |
| `saturating_add(other)` | addition without overflow        |
| `saturating_sub(other)` | subtraction without underflow    |

### Constants

| Constant     | Meaning                        |
| ------------ | ------------------------------ |
| `Time::ZERO` | zero duration                  |
| `Time::MAX`  | maximum representable duration |

### `Units` methods

`ns()`, `us()`, `ms()`, `s()`.

## Frequency

`Frequency` stores whole hertz in a `u32`.

| Method                     | Result                                     |
| -------------------------- | ------------------------------------------ |
| `Frequency::from_hz(u32)`  | hertz                                      |
| `Frequency::from_khz(u32)` | kilohertz, saturating                      |
| `Frequency::from_mhz(u32)` | megahertz, saturating                      |
| `as_hz()`                  | whole hertz                                |
| `as_khz()`                 | whole kilohertz, rounded down              |
| `period()`                 | period in whole microseconds, rounded down |
| `Frequency::ZERO`          | zero hertz                                 |

`Units` methods: `hz()`, `khz()`, `mhz()`.

## Baud

`Baud` stores a UART baud rate as a `u32`.

| Method                 | Result         |
| ---------------------- | -------------- |
| `Baud::from_baud(u32)` | raw baud value |
| `as_baud()`            | raw baud value |

`Units` method: `baud()`.

## Voltage

`Voltage` stores whole microvolts in a `u32`.

| Method                  | Result                         |
| ----------------------- | ------------------------------ |
| `Voltage::from_uv(u32)` | microvolts                     |
| `Voltage::from_mv(u32)` | millivolts, saturating         |
| `Voltage::from_v(u32)`  | volts, saturating              |
| `as_uv()`               | whole microvolts               |
| `as_mv()`               | whole millivolts, rounded down |
| `as_v()`                | whole volts, rounded down      |

`Units` methods: `uv()`, `mv()`, `v()`.

## Current

`Current` stores whole microamperes in a `u32`.

| Method                  | Result                           |
| ----------------------- | -------------------------------- |
| `Current::from_ua(u32)` | microamperes                     |
| `Current::from_ma(u32)` | milliamperes, saturating         |
| `Current::from_a(u32)`  | amperes, saturating              |
| `as_ua()`               | whole microamperes               |
| `as_ma()`               | whole milliamperes, rounded down |
| `as_a()`                | whole amperes, rounded down      |

`Units` methods: `ua()`, `ma()`, `a()`.

## Power

`Power` stores whole microwatts in a `u32`. The facade name is `ElectricPower`.

| Method                | Result                         |
| --------------------- | ------------------------------ |
| `Power::from_uw(u32)` | microwatts                     |
| `Power::from_mw(u32)` | milliwatts, saturating         |
| `Power::from_w(u32)`  | watts, saturating              |
| `as_uw()`             | whole microwatts               |
| `as_mw()`             | whole milliwatts, rounded down |
| `as_w()`              | whole watts, rounded down      |

`Units` methods: `uw()`, `mw()`, `w()`.

## Percent

`Percent` stores a duty cycle as a `u8` in `0..=100`.

| Item                | Meaning                         |
| ------------------- | ------------------------------- |
| `Percent::new(u32)` | clamps values above 100         |
| `Percent::ZERO`     | 0 percent                       |
| `Percent::FULL`     | 100 percent                     |
| `as_percent()`      | value in `0..=100`              |
| `as_per_mille()`    | tenths of a percent, `0..=1000` |

`Units` method: `percent()`.

## Bytes

`Bytes` stores a byte count as a `u32`.

| Method                   | Result                     |
| ------------------------ | -------------------------- |
| `Bytes::from_bytes(u32)` | bytes                      |
| `Bytes::from_kib(u32)`   | kibibytes, 1024 bytes      |
| `Bytes::from_mib(u32)`   | mebibytes, 1,048,576 bytes |
| `as_bytes()`             | whole bytes                |
| `as_kib()`               | whole kibibytes            |
| `as_mib()`               | whole mebibytes            |
| `Bytes::ZERO`            | zero bytes                 |

`Units` methods: `bytes()`, `kib()`, `mib()`.

## Examples

```rust
use una::{Time, Units};

assert_eq!(500.ms(), Time::from_ms(500));
assert_eq!(2.s(), Time::from_secs(2));
assert_eq!(1_001.ns(), Time::from_us(2));
assert_eq!(101.percent().as_percent(), 100);
assert_eq!(2.kib().as_bytes(), 2048);
```

## See also

- [Time](time.md)
- [PWM](pwm.md)
- [UART](uart.md)
