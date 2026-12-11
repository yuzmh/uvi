# Filters

## Synopsis

```rust
use una::{Ema, Hysteresis, Median, MovingAverage};

let mut ema = Ema::new(3);
let smoothed = ema.update(sensor_read());

let mut window = MovingAverage::<8>::new();
let average = window.update(sensor_read());

let mut median = Median::<5>::new();
let clean = median.update(sensor_read());

let mut switch = Hysteresis::new(40, 60);
let active = switch.update(sensor_read());
```

## Description

The `filter` module removes noise from integer sensor readings without heap
allocation. The window length of `MovingAverage` and `Median` is a const
generic, so the buffer is stored inline in the value.

The module is enabled by the optional `filter` feature and works on the host.

## Types

| Type               | Storage        | Use                            |
| ------------------ | -------------- | ------------------------------ |
| `Ema`              | inline         | Smooth, low-pass response.     |
| `MovingAverage<N>` | `N` samples    | Averaging a fixed window.      |
| `Median<N>`        | `N` samples    | Rejecting spikes and outliers. |
| `Hysteresis`       | two thresholds | Debouncing a threshold.        |

## `Ema`

`Ema::new(shift)` smooths with a weight of `1 / 2^shift`. A shift of 1 reacts
quickly, a shift of 8 is slow. Values outside `1..=8` are clamped.

| Method                  | Description                             |
| ----------------------- | --------------------------------------- |
| `update(sample) -> i32` | Feeds a sample and returns the average. |
| `value() -> i32`        | Current average.                        |
| `reset(value)`          | Jumps to a value without smoothing.     |

## `MovingAverage<N>`

`update` returns the average of the samples seen so far. The sum saturates in
`i32`; keep the window short enough that a full window of samples fits, which is
the normal case for sensor readings. `len` and `is_empty` report the window fill
level.

## `Median<N>`

The window is copied and sorted on every update, which costs `O(N^2)` in the
worst case. Keep `N` small, typically 3 to 9. No allocation is performed.

## `Hysteresis`

`Hysteresis::new(low, high)` turns on above `high` and off below `low`. It is
the right tool for a thermostat, a light threshold, or a noisy limit switch.
`reset(state)` forces the output.

## See also

- [Math](math.md)
- [PID](pid.md)
- [Buttons](button.md)
