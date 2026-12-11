# Ramping

## Synopsis

```rust
use una::Ramp;

let mut ramp = Ramp::new(5);

loop {
    let command = ramp.update(target);
    set_motor(command);
    delay_10ms();
}
```

## Description

`Ramp` limits how fast a command can change. It sits between a controller, a
joystick, or a protocol command and the actuator, preventing current spikes and
mechanical shock.

`Ramp` moves by at most a fixed number of units per call. The slope therefore
depends on the loop rate: `Ramp::new(5)` called every 10 ms gives
500 units per second. This is the smallest possible slew limiter: one
comparison and one saturating add, no timer and no division.

The module is enabled by the optional `ramp` feature and works on the host.

## API

| Method                   | Description                          |
| ------------------------ | ------------------------------------ |
| `Ramp::new(max_step)`    | Creates a limiter at zero.           |
| `update(target) -> i32`  | Moves toward the target by one step. |
| `value() -> i32`         | Current value.                       |
| `reset(value)`           | Jumps to a value.                    |
| `set_max_step(max_step)` | Changes the step.                    |

## Example

```rust
use una::{Ramp, Units};

let mut ramp = Ramp::new(10);

loop {
    let target = read_command();
    let output = ramp.update(target);
    set_motor(output);

    una::delay(10.ms());
}
```

## See also

- [PID](pid.md)
- [Steppers](stepper.md)
- [Servo](servo.md)
