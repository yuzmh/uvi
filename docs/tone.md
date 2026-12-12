# Tone

## Synopsis

```rust
use uvi::{Note, Pin, Tone, Units};

let pin = Pin::new(8, uvi::Mode::Output)?;
let mut tone = Tone::new(pin);

tone.play(440.hz(), 200.ms());

let melody = [
    Note::new(262, 200),
    Note::new(330, 200),
    Note::new(392, 400),
    Note::rest(100),
];
tone.play_melody(&melody);
```

## Description

`Tone` generates a square wave on a pin for a buzzer, a small speaker, or a
piezo. It uses busy-wait delays instead of a timer, so it works on every
supported MCU and never conflicts with PWM, servos, or the millisecond time base.

`play` and `play_melody` block for the duration of the note. Interrupts stay
enabled, so serial reception and the millisecond counter keep working.

The module is enabled by the optional `tone` feature.

For a non-blocking output, `PwmTone` uses a PWM timer channel at 50% duty. The
pin must be PWM-capable, and the timer is shared with other PWM channels at the
same frequency:

```rust
use uvi::{Mode, PwmTone, Units, pin};

let mut tone = PwmTone::new(pin!(9, Mode::Output), 440.hz())?;
tone.frequency(880.hz())?;
tone.stop();
```

## API

| Method                   | Description                       |
| ------------------------ | --------------------------------- |
| `Tone::new(pin) -> Tone` | Claims the pin and drives it low. |
| `play(Frequency, Time)`  | Plays one note.                   |
| `play_note(Note)`        | Plays a [`Note`](#notes).         |
| `play_melody(&[Note])`   | Plays every note in order.        |
| `stop()`                 | Drives the pin low.               |
| `into_pin() -> Pin`      | Releases the buzzer pin.          |

A frequency of zero is a rest. Frequencies above 20 kHz are clamped to 20 kHz.
The blocking tone leaves the pin low when the note ends.

## `PwmTone`

| Method                                    | Description                               |
| ----------------------------------------- | ----------------------------------------- |
| `PwmTone::new(pin, freq) -> Result<Self>` | Starts a 50% duty cycle on a PWM channel. |
| `frequency(Frequency) -> Result<()>`      | Changes the output frequency.             |
| `get_freq() -> Frequency`                 | Returns the actual timer frequency.       |
| `start()`                                 | Starts or resumes the output.             |
| `stop()`                                  | Stops the output without releasing it.    |

## Notes

| Item                           | Description                                |
| ------------------------------ | ------------------------------------------ |
| `Note::new(hz, ms)`            | Builds a note from hertz and milliseconds. |
| `Note::rest(ms)`               | Builds a silent note.                      |
| `Note { frequency, duration }` | Public fields.                             |
| `midi(note: u8) -> Frequency`  | Converts a MIDI note number to hertz.      |

`midi(69)` is A4 at 440 Hz and `midi(60)` is C4. The conversion uses a semitone
table and octave shifts, so it needs no floating point.

## Notes on timing

The half period is generated with `delay_us`, so the accuracy depends on the CPU
clock and on interrupt activity. A long interrupt handler stretches the note by
a few microseconds, which is inaudible. Very high frequencies leave less time
between toggles; the practical upper limit on a 16 MHz AVR is around 10–20 kHz.

## See also

- [Time](time.md)
- [Servo](servo.md)
- [Units](units.md)
