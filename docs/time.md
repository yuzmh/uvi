# Time

## Units

```rust
use una::Units;

let a = 500.ns();
let b = 250.us();
let c = 500.ms();
let d = 2.s();
```

`Time` stores whole microseconds in a `u32`. The representable range is about
71 minutes. Nanosecond input is rounded up so a delay is never shorter than
requested. Conversions saturate.

Other unit families are available for frequencies, baud rates, voltages,
currents, power, percentages, and byte counts.

## Delay

```rust
use una::{Units, delay};

delay(500.ms());
```

`delay` is a busy wait. Interrupts stay enabled, so handlers still run and
extend the wall-clock duration. It uses no timer peripheral.

## Monotonic time

```rust
use una::{Instant, Units};

let start = Instant::now();
delay(10.ms());
let elapsed = start.elapsed();
```

`Instant` is a wrapping 32-bit millisecond counter maintained by the Timer0
compare-match interrupt. It requires global interrupts to be enabled. The
counter wraps after about 49.7 days; elapsed-time arithmetic wraps correctly.

## Software timers

```rust
use una::{Timer, Units};

let mut timer = Timer::every(500.ms());

if timer.ready() {
    // runs once per period
}
```

`Timer::every` is periodic; `Timer::after` is one-shot. Both have 1 ms
resolution and round sub-millisecond periods up.

Methods:

- `ready()` checks and advances the deadline.
- `reset()` restarts from now.
- `stop()` disables the timer until reset or a period change.
- `get_period()` returns the stored period.
- `set_period()` changes and restarts the timer.

A periodic timer advances by exactly one period. If the application falls more
than one period behind, the schedule resynchronises instead of firing
repeatedly in a tight loop.

## Hardware timer

```rust
use una::{HwTimer, Units};

let mut timer = HwTimer::new();
timer.freq(1_000_000.hz())?;
timer.start();
let count = timer.count();
timer.stop();
```

`HwTimer` uses 16-bit Timer1 in normal mode as a plain counter. It exposes
`new`, `freq`, `get_freq`, `start`, `stop`, `reset`, and `count`.

## Resource notes

- The `timer` feature reserves Timer0 as the millisecond time base.
- PWM on Timer0 returns `Error::Conflict` when `timer` is enabled.
- `HwTimer` and Timer1 PWM share Timer1. Do not use both simultaneously.
