# Ramping

## Synopsis

```rust
use una::{Ramp, Slew};

let mut ramp = Ramp::new(5);
let command = ramp.update(target);

let mut slew = Slew::new(1_000);
let command = slew.update(target, 10);
```

## Description

`Ramp` and `Slew` limit how fast a command can change. They sit between a
controller, a joystick, or a protocol command and the actuator, and they prevent
current spikes, mechanical shock, and setpoint steps.

Both types are enabled by the default `ramp` feature and work on the host.

## `Ramp`

`Ramp::new(max_step)` moves at most `max_step` units per call. The limit is
independent of time, so the slope depends on how often `update` is called. Use
it when the loop rate is fixed and known.

| Method                   | Description                          |
| ------------------------ | ------------------------------------ |
| `update(target) -> i32`  | Moves toward the target by one step. |
| `value() -> i32`         | Current value.                       |
| `reset(value)`           | Jumps to a value.                    |
| `set_max_step(max_step)` | Changes the step.                    |

## `Slew`

`Slew::new(units_per_second)` takes the elapsed time in milliseconds on every
call, so the behavior does not depend on the loop rate. A budget of
`rate * dt_ms / 1000` is applied.

| Method                         | Description              |
| ------------------------------ | ------------------------ |
| `update(target, dt_ms) -> i32` | Moves toward the target. |
| `value() -> i32`               | Current value.           |
| `reset(value)`                 | Jumps to a value.        |
| `set_rate(units_per_second)`   | Changes the rate.        |

## Example

```rust
use una::{Slew, Units};

let mut slew = Slew::new(2_000);

loop {
    let target = read_command();
    let output = slew.update(target, 10);
    set_motor(output);

    una::delay(10.ms());
}
```

## See also

- [PID](pid.md)
- [Steppers](stepper.md)
- [Servo](servo.md)
