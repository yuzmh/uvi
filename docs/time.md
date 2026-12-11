# Time

## Synopsis

```rust
use una::{Instant, Timer, Units, delay};

delay(500.ms());

let start = Instant::now();
let mut timer = Timer::every(1.s());
```

## Description

`Time` represents a duration. `Instant` is a monotonic timestamp. `Timer` is a
non-blocking software timer with 1 ms resolution. `HwTimer` exposes Timer1 as a
plain 16-bit counter.

The `timer` feature enables this module. On AVR it reserves Timer0 as the
millisecond time base and uses Timer1 for `HwTimer`.

## Types

| Type | Feature | Role |
| --- | --- | --- |
| `Time` | always | Duration in whole microseconds |
| `Instant` | `timer` | Wrapping 32-bit millisecond timestamp |
| `Timer` | `timer` | Periodic or one-shot software timer |
| `HwTimer` | `timer` | 16-bit hardware counter |
| `Schedule` | always, `una-core` | Low-level deadline scheduler used by `Timer` |

## Free functions

### `delay`

```rust
pub fn delay(time: Time)
```

Busy-waits for at least `time`. Interrupts remain enabled, so handlers still run
and extend the wall-clock duration. No timer is reserved. The request is split
into chunks so the cycle multiplication cannot overflow.

## `Instant`

| Method | Description |
| --- | --- |
| `Instant::now() -> Instant` | Reads the millisecond counter. |
| `elapsed() -> Time` | Time elapsed since the instant. |
| `as_millis() -> u32` | Raw timestamp. |

The counter is maintained by the Timer0 compare-match interrupt. Global
interrupts must be enabled for time to advance. The counter wraps after about
49.7 days; `elapsed` uses wrapping arithmetic.

## `Timer`

| Method | Description |
| --- | --- |
| `Timer::every(period: Time) -> Timer` | Periodic timer. |
| `Timer::after(delay: Time) -> Timer` | One-shot timer. |
| `ready() -> bool` | Checks and advances the deadline. |
| `reset()` | Restarts from now. |
| `stop()` | Disables until reset or a period change. |
| `get_period() -> Time` | Returns the stored period. |
| `set_period(period: Time)` | Changes and restarts the timer. |

Both constructors round the period up to whole milliseconds. A zero periodic
period is raised to 1 ms.

A periodic timer advances by exactly one period. If the application falls more
than one period behind, the schedule resynchronises to `now + period` instead of
firing repeatedly in a tight loop.

A one-shot timer reports `true` once and then stays inactive until reset.

## `HwTimer`

| Method | Description |
| --- | --- |
| `HwTimer::new()` | Stops Timer1 and clears its counter. |
| `freq(Frequency) -> Result<()>` | Selects the closest prescaler. |
| `get_freq() -> Frequency` | Returns the actual tick frequency. |
| `start()` | Connects the clock. |
| `stop()` | Disconnects the clock. |
| `reset()` | Clears the counter. |
| `count() -> u16` | Reads the counter atomically. |

Prescalers are 1, 8, 64, 256, and 1024. Frequencies below `CPU_HZ / 1024` or
zero return `Error::InvalidFrequency`. The timer runs in normal mode and wraps
from `0xFFFF` to zero.

`HwTimer` owns Timer1; do not use Timer1 PWM at the same time.

## Resource conflicts

| Resource | Rule |
| --- | --- |
| Timer0 | Reserved by `timer`; Timer0 PWM returns `Error::Conflict`. |
| Timer1 | Shared by `HwTimer` and PWM; use one at a time. |
| Timer2 | Available for PWM. |

## Example

```rust
use una::{Timer, Units};

let mut periodic = Timer::every(500.ms());
let mut one_shot = Timer::after(2.s());

if periodic.ready() {
    // every 500 ms
}

if one_shot.ready() {
    // exactly once, about 2 s after construction
}
```

## Notes

- Resolution is 1 ms.
- Sub-millisecond periods round up.
- The AVR millisecond source is Timer0 CTC compare-match A.
- QEMU does not model Timer0 compare interrupts accurately; real-time timing
  requires hardware.

## See also

- [Units](units.md)
- [PWM](pwm.md)
- [Interrupts](interrupts.md)
