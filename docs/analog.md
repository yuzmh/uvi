# Analog

## ADC

```rust
use una::{Adc, Mode, Pin};

let pin = Pin::new(14, Mode::Analog)?;
let mut adc = Adc::new(pin)?;
let sample = adc.read();
let bits = adc.resolution();
```

The ADC uses AVcc as reference, a /128 prescaler, and right-adjusted 10-bit
results. `read` is blocking and returns `0..=1023`.

Analog-capable pins:

| Device | Pins | Channels |
| --- | --- | --- |
| ATmega328P | 14..=19 | ADC0..ADC5 |
| ATmega2560 | 54..=69 | ADC0..ADC15 |

`Adc::new` takes ownership of the pin and disables its digital input buffer.

## PWM

```rust
use una::{Mode, Pin, Pwm, Units};

let pin = Pin::new(9, Mode::Input)?;
let mut pwm = Pwm::new(pin, 1.khz())?;
pwm.duty(50.percent())?;
pwm.start();
```

PWM frequency is a property of the timer. All live channels on one timer share
the same frequency. A conflicting configuration returns `Error::Conflict`.

Methods: `new`, `duty`, `get_duty`, `freq`, `get_freq`, `start`, `stop`.

8-bit timers use phase-correct PWM with `TOP = 255`. 16-bit timers use fast PWM
mode 14 with `ICR` as `TOP`. Outputs are non-inverting.

PWM pins:

| Device | Pins |
| --- | --- |
| ATmega328P | 3, 5, 6, 9, 10, 11 |
| ATmega2560 | 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 44, 45, 46 |

Timer0 PWM is rejected when the `timer` feature is enabled. `HwTimer` and
Timer1 PWM share Timer1 and must not be used simultaneously.
