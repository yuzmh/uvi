# PID

## Synopsis

```rust
use una::Pid;

let mut pid = Pid::new(256, 64, 32);
pid.set_limits(-255, 255);

loop {
    let command = pid.update(setpoint, measured, 10);
    motor(command);
}
```

## Description

`Pid` is a fixed-point PID controller. Gains are in Q8 format: `256` means
`1.0`, `128` means `0.5`, and `384` means `1.5`. No floating point is used.

The module is enabled by the optional `pid` feature and is also available on
the host for tests.

## Configuration

| Method                        | Description                          |
| ----------------------------- | ------------------------------------ |
| `Pid::new(kp, ki, kd) -> Pid` | Creates a controller with Q8 gains.  |
| `set_gains(kp, ki, kd)`       | Replaces the gains.                  |
| `set_limits(min, max)`        | Bounds the command and the integral. |
| `reset()`                     | Clears the integral and history.     |

Reversed limits are swapped. The default output range is the full `i32` range.
The integral term is clamped to the output range, which provides anti-windup
without a second set of limits.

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
- `set_limits` clamps both the output and the integral, so the controller does
  not wind up while the actuator saturates.
- Use `Ramp` between the controller and a motor to limit the command slope.

## See also

- [Filters](filters.md)
- [Ramping](ramp.md)
- [Math](math.md)
