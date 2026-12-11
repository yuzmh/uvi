# Steppers

## Synopsis

```rust
use una::{Mode, Pin, Stepper, Units};

let [a, b, c, d] = pins![
    (4, Mode::Output),
    (5, Mode::Output),
    (6, Mode::Output),
    (7, Mode::Output),
];

let mut stepper = Stepper::new([a, b, c, d])?;
stepper.set_half_step(true);
stepper.step_blocking(200, 2.ms());
```

## Description

`stepper` drives the two common stepper interfaces:

- `Stepper` for a four-wire unipolar motor through a transistor array or a
  ULN2003-style board;
- `StepDir` for a step/direction driver such as an A4988 or DRV8825.

Both are blocking helpers: the delay per step is passed in, so the caller
decides the speed. Use `Ramp` or `Slew` to shape the speed profile when the
motor must accelerate smoothly.

The module is enabled by the default `stepper` feature.

## `Stepper`

| Method                                   | Description                              |
| ---------------------------------------- | ---------------------------------------- |
| `Stepper::new([Pin; 4]) -> Result<Self>` | Configures `IN1..IN4` and releases them. |
| `set_half_step(bool)`                    | Selects 8-phase half stepping.           |
| `is_half_step() -> bool`                 | Returns the selected mode.               |
| `step(forward)`                          | Energizes the next phase.                |
| `step_blocking(steps, period)`           | Steps with a delay between phases.       |
| `release()`                              | Turns all coils off.                     |
| `is_released() -> bool`                  | Returns `true` when the coils are off.   |
| `position() -> i32`                      | Signed step position.                    |
| `pins() -> &[Pin; 4]`                    | Returns the phase pins.                  |

The pin order is the driver order: `IN1`, `IN2`, `IN3`, `IN4`. Full stepping uses
the two-phase sequence for more torque; half stepping alternates single-phase
and two-phase states for finer resolution.

`step_blocking` with a negative count runs backwards. A zero period steps as
fast as the CPU can, which is rarely useful for a real motor.

## `StepDir`

| Method                                    | Description                             |
| ----------------------------------------- | --------------------------------------- |
| `StepDir::new(step, dir) -> Result<Self>` | Configures the step and direction pins. |
| `step(forward)`                           | Emits one 2 µs step pulse.              |
| `step_blocking(steps, period)`            | Emits `steps` pulses at one per period. |
| `position() -> i32`                       | Signed step position.                   |

Enable the driver separately with a normal `Pin`; `StepDir` does not own an
enable pin.

## Example

```rust
use una::{StepDir, Units};

let step = una::pin!(2, una::Mode::Output);
let dir = una::pin!(3, una::Mode::Output);
let mut driver = StepDir::new(step, dir)?;

driver.step_blocking(1_000, 1.ms());
```

## See also

- [Ramping](ramp.md)
- [GPIO](gpio.md)
- [Time](time.md)
