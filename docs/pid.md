# PID

## Synopsis

```rust
use una::Pid;

let mut pid = Pid::new(256, 64, 32);
pid.set_output_limits(-255, 255);

loop {
    let command = pid.update(setpoint, measured, 10);
    motor(command);
}
```

## Description

`Pid` is a fixed-point PID controller. Gains are in Q8 format: `256` means
`1.0`, `128` means `0.5`, and `384` means `1.5`. No floating point is used.

The module is enabled by the default `pid` feature and is also available on the
host for tests.

## Configuration

| Method                          | Description                          |
| ------------------------------- | ------------------------------------ |
| `Pid::new(kp, ki, kd) -> Pid`   | Creates a controller with Q8 gains.  |
| `set_gains(kp, ki, kd)`         | Replaces the gains.                  |
| `gains() -> (i32, i32, i32)`    | Returns the current gains.           |
| `set_output_limits(min, max)`   | Bounds the command.                  |
| `set_integral_limits(min, max)` | Bounds the integral in output units. |
| `integral() -> i32`             | Returns the integral term.           |
| `reset()`                       | Clears the integral and the history. |

Reversed limits are swapped. The default output range is the full `i32` range;
the default integral range is `-32_768..=32_767`.

## `update`

```rust
pub fn update(&mut self, setpoint: i32, measured: i32, dt_ms: u32) -> i32
```

The error is `setpoint - measured`. The proportional term is `kp * error / 256`.
The integral term accumulates `ki * error * dt` and is clamped. The derivative
term acts on the measurement, not on the error, to avoid a derivative kick when
the setpoint changes:

```text
derivative = -kd * (measured - previous) * 1000 / (256 * dt_ms)
```

A `dt_ms` of zero leaves the integral unchanged and disables the derivative,
which is useful when the controller is called more than once per millisecond.

## Tuning notes

- Start with `ki = 0` and `kd = 0`, raise `kp` until the response is fast but
  stable, then add `ki` to remove the steady-state error.
- Add `kd` only if the measurement is not too noisy; the derivative amplifies
  noise.
- Set the integral limits to the maximum command so the controller does not
  wind up while the actuator saturates.
- Use `Slew` or `Ramp` between the controller and a motor to limit the command
  slope.

## See also

- [Filters](filters.md)
- [Ramping](ramp.md)
- [Math](math.md)
