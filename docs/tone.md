# Tone

## Synopsis

```rust
use uvi::{Mode, Tone, Units, midi, pin};

let mut tone = Tone::new(pin!(9, Mode::Output), 440.hz())?;
tone.frequency(880.hz())?;
tone.stop();
tone.start();
```

## Description

`Tone` generates a non-blocking square wave through a PWM channel. It keeps a
50% duty cycle and never delays the caller: the timer runs in the background.

The pin must be PWM-capable. The first tone on a timer claims it at the requested
frequency; additional PWM channels on the same timer must use the same
frequency. The optional `tone` feature implies `pwm`.

Use [`Tone::stop`](tone.md) to silence the output without releasing the timer,
and [`Tone::start`](tone.md) to resume it. Dropping the tone releases the timer
and the pin.

## API

| Method                                 | Description                               |
| -------------------------------------- | ----------------------------------------- |
| `Tone::new(pin, freq) -> Result<Tone>` | Starts a 50% duty cycle on a PWM channel. |
| `frequency(Frequency) -> Result<()>`   | Changes the output frequency.             |
| `get_freq() -> Frequency`              | Returns the actual timer frequency.       |
| `start()`                              | Starts or resumes the output.             |
| `stop()`                               | Stops the output without releasing it.    |

## MIDI notes

```rust
use uvi::{Mode, Tone, midi, pin};

let mut tone = Tone::new(pin!(9, Mode::Output), midi(69))?; // A4, 440 Hz
```

`midi(69)` is A4 and `midi(60)` is C4. The conversion uses a semitone table and
octave shifts, so it needs no floating point.

## Notes on timing

The frequency comes from the PWM timer, not from busy-wait delays. Accuracy and
the usable range depend on the CPU clock, the selected timer, and its prescaler.
Changing the frequency of a timer shared by other PWM channels returns
[`Error::Conflict`](errors.md).

## See also

- [PWM](pwm.md)
- [Time](time.md)
- [Units](units.md)
