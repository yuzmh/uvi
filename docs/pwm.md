# PWM

## Synopsis

```rust
use una::{Mode, Pin, Pwm, Units};

let pin = Pin::new(9, Mode::Input)?;
let mut pwm = Pwm::new(pin, 1.khz())?;
pwm.duty(50.percent());
pwm.start();
```

## Description

`Pwm` drives one timer compare channel. The pin is owned by the handle. The
timer frequency is shared by all channels of the same timer; duty cycle is
independent per channel.

## Methods

| Method                               | Description                              |
| ------------------------------------ | ---------------------------------------- |
| `Pwm::new(pin, freq) -> Result<Pwm>` | Claims a PWM pin and programs the timer. |
| `duty(Percent)`                      | Writes the compare value.                |
| `get_duty() -> Percent`              | Returns the cached duty.                 |
| `freq(Frequency) -> Result<()>`      | Changes the timer frequency.             |
| `get_freq() -> Frequency`            | Returns the actual frequency.            |
| `start()`                            | Connects the compare output.             |
| `stop()`                             | Disconnects the compare output.          |

The constructor leaves the output disconnected. Call `start` to drive the pin.

`Pwm` claims its timer while at least one channel is alive. Creating a PWM
channel for a timer already owned by `Servo` or `HwTimer` returns
`Error::Conflict`, and so does creating those drivers while Timer1 PWM exists.

## PWM pins

### ATmega328P

| Pin | Timer / channel |
| --- | --------------- |
| 3   | Timer2 B        |
| 5   | Timer0 B        |
| 6   | Timer0 A        |
| 9   | Timer1 A        |
| 10  | Timer1 B        |
| 11  | Timer2 A        |

The ATmega328PB uses the same PWM pin map.

### ATmega2560

| Pin | Timer / channel |
| --- | --------------- |
| 2   | Timer3 B        |
| 3   | Timer3 C        |
| 4   | Timer0 B        |
| 5   | Timer3 A        |
| 6   | Timer4 A        |
| 7   | Timer4 B        |
| 8   | Timer4 C        |
| 9   | Timer2 B        |
| 10  | Timer2 A        |
| 11  | Timer1 A        |
| 12  | Timer1 B        |
| 13  | Timer0 A        |
| 44  | Timer5 C        |
| 45  | Timer5 B        |
| 46  | Timer5 A        |

### ATmega32U4

| Pin | Timer / channel |
| --- | --------------- |
| 3   | Timer0 B        |
| 5   | Timer3 A        |
| 6   | Timer4 D        |
| 9   | Timer1 A        |
| 10  | Timer1 B        |
| 11  | Timer0 A        |
| 13  | Timer4 A        |

The ATmega16U4 uses the same PWM pin map.

### ATmega32U2

| Pin | Timer / channel                       |
| --- | ------------------------------------- |
| 7   | Timer0 A (`OC0A`; shared with `OC1C`) |
| 13  | Timer1 B (`OC1B`)                     |
| 14  | Timer1 A (`OC1A`)                     |
| 16  | Timer0 B (`OC0B`)                     |

`PB7` is shared by `OC0A` and `OC1C`; only the Timer0 function is mapped.

### ATmega1284P

| Pin | Timer / channel |
| --- | --------------- |
| 11  | Timer0 A        |
| 12  | Timer0 B        |
| 14  | Timer3 A        |
| 15  | Timer3 B        |
| 28  | Timer1 B        |
| 29  | Timer1 A        |
| 30  | Timer2 B        |
| 31  | Timer2 A        |

### ATtiny85

| Pin | Timer / channel |
| --- | --------------- |
| 0   | Timer0 A        |
| 1   | Timer0 B        |

### ATtiny84

| Pin | Timer / channel |
| --- | --------------- |
| 2   | Timer0 A        |
| 7   | Timer0 B        |
| 6   | Timer1 A        |
| 5   | Timer1 B        |

### ATtiny88

| Pin | Timer / channel |
| --- | --------------- |
| 30  | Timer0 A        |
| 29  | Timer0 B        |
| 10  | Timer1 A        |
| 9   | Timer1 B        |

## Frequency model

8-bit timers use phase-correct PWM with `TOP = 255`:

```text
f = CPU_HZ / (2 * prescaler * 256)
```

16-bit timers use fast PWM mode 14 with `ICR` as `TOP`:

```text
TOP = CPU_HZ / (prescaler * f) - 1
f   = CPU_HZ / (prescaler * (TOP + 1))
```

The ATmega32U4 and ATmega16U4 Timer4 use 10-bit fast PWM with fixed `TOP = 1023`:

```text
f = CPU_HZ / (prescaler * 1024)
```

The driver chooses the prescaler with the smallest frequency error.

## Duty cycle

`Percent` is bounded to `0..=100` when it is constructed, so `duty` accepts any
`Percent` value and returns `()`. The compare value is derived from `TOP`:

```text
compare = (TOP + 1) * percent / 100
```

A value of 0 produces no pulse; 100 produces the maximum compare value. Some
timer modes cannot reach a mathematically exact 100% level; the maximum
available compare value is used.

## Resource conflicts

| Resource                           | Rule                                                              |
| ---------------------------------- | ----------------------------------------------------------------- |
| Timer0                             | Reserved by `timer`; its PWM pins return `Error::Conflict`.       |
| Timer1                             | Shared with `HwTimer`; use one at a time.                         |
| Shared timer frequency             | Different frequencies on the same timer return `Error::Conflict`. |
| `freq` with multiple live channels | Returns `Error::Conflict`.                                        |

## Example

```rust
use una::{Mode, Pin, Pwm, Units};

fn configure_led() -> una::Result<Pwm> {
    let pin = Pin::new(9, Mode::Input)?;
    let mut pwm = Pwm::new(pin, 1.khz())?;
    pwm.duty(25.percent());
    pwm.start();
    Ok(pwm)
}
```

## Notes

- Outputs are non-inverting.
- Frequency is timer-wide; duty is channel-wide.
- `Drop` disconnects the channel and releases timer state when the last channel
  is gone.
- Actual frequencies can differ from the request by timer rounding.

## See also

- [Time](time.md)
- [ADC](adc.md)
- [Errors](errors.md)
