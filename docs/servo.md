# Servo

## Synopsis

```rust
use una::{Pin, Servo, Mode};

let pin = Pin::new(9, Mode::Output)?;
let mut servo = Servo::new(pin)?;

servo.write_degrees(90)?;
servo.write_us(1_500)?;
servo.write_percent(50.percent())?;
```

## Description

`Servo` drives hobby servos that expect a 1–2 ms pulse every 20 ms. Up to eight
channels share one 16-bit timer.

`servo` is an optional feature. It is not part of the default set because it
reserves Timer1 on the parts that have one and is not available on the ATtiny85,
which only has an 8-bit Timer1.

## Hardware

| Item         | Value                                       |
| ------------ | ------------------------------------------- |
| Frame period | 20 ms                                       |
| Pulse range  | 100–10 000 µs accepted, 500–2500 µs default |
| Resolution   | 0.5 µs at 16 MHz, 1 µs at 8 MHz             |
| Channels     | 8                                           |
| Timer        | Timer1, 16-bit, CTC mode, divide-by-8       |

Pulses are sent sequentially inside one frame: compare match A starts the
frame, compare match B ends the current pulse and schedules the next channel.
With eight channels the total pulse time can reach 20 ms, which is exactly one
frame.

The module is supported on the ATmega328P/PB, ATmega2560, ATmega32U4/16U4,
ATmega32U2, ATmega1284P, ATtiny84, and ATtiny88. Selecting `servo` on the
ATtiny85 is a compile error.

## API

| Method                                    | Description                             |
| ----------------------------------------- | --------------------------------------- |
| `Servo::new(pin) -> Result<Servo>`        | Claims the pin and a bank slot.         |
| `write_us(us) -> Result<()>`              | Sets the pulse width in microseconds.   |
| `write_degrees(degrees) -> Result<()>`    | Maps 0–180° onto the configured range.  |
| `write_percent(percent) -> Result<()>`    | Maps 0–100 % onto the configured range. |
| `set_range(min_us, max_us) -> Result<()>` | Calibrates the endpoint pulses.         |
| `width_us() -> u16`                       | Last width set through the handle.      |
| `number() -> u8`                          | Board pin number.                       |

`write_us(0)` detaches the channel: the pin stays low and no pulse is sent. The
next non-zero width reattaches it.

Default endpoints are 500 µs and 2500 µs. Many servos are happier with
1000–2000 µs; call `set_range` to match the datasheet.

## Resource rules

Timer1 is claimed by the first servo and released when the last one is dropped.
Creating a servo while `Pwm`, `HwTimer`, or another timer user owns Timer1
returns `Error::Conflict`. Creating more than eight servos also returns
`Error::Conflict`.

Dropping a `Servo` drives its pin low and frees its slot. Dropping the last
servo stops Timer1 and releases it.

## Example

```rust
use una::{Pin, Servo, Mode, Units};

let pin = Pin::new(9, Mode::Output)?;
let mut servo = Servo::new(pin)?;
servo.set_range(1_000, 2_000)?;

loop {
    servo.write_degrees(0)?;
    una::delay(1.s());
    servo.write_degrees(180)?;
    una::delay(1.s());
}
```

## Jitter

The pulse start and end are interrupt-driven. A long critical section or a
high-priority interrupt can move an edge by a few microseconds, which servos
tolerate. Keep other interrupt handlers short.

## See also

- [PWM](pwm.md)
- [Time](time.md)
- [Interrupts](interrupts.md)
