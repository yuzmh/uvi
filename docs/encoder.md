# Encoders

## Synopsis

```rust
use una::{EncoderPins, Mode, Pin};

let a = Pin::new(2, Mode::InputPullup)?;
let b = Pin::new(3, Mode::InputPullup)?;
let mut encoder = EncoderPins::new(a, b)?;

loop {
    encoder.update();

    if encoder.position() >= 4 {
        encoder.reset();
        next_item();
    }
}
```

## Description

`Encoder` decodes a two-channel quadrature signal with a lookup table. Each valid
one-bit transition moves the position by one quarter step; a two-bit jump is
ignored because it means a sample was lost. The position therefore cannot drift
when the main loop misses a sample.

`EncoderPins` claims both pins, enables their pull-ups, and reads them for you.

Both types are part of the default `encoder` feature.

## `Encoder`

| Method                              | Description                     |
| ----------------------------------- | ------------------------------- |
| `Encoder::new()`                    | Starts at position zero.        |
| `update(a, b) -> Option<Direction>` | Decodes one sample.             |
| `position() -> i32`                 | Position in quarter steps.      |
| `reset()`                           | Sets the position to zero.      |
| `set_reverse(bool)`                 | Inverts the reported direction. |
| `quarter_steps() -> i32`            | Constant four.                  |

`Direction` is `Forward` or `Backward`. `update` returns `None` for a repeated
or invalid sample.

## `EncoderPins`

| Method                          | Description                            |
| ------------------------------- | -------------------------------------- |
| `new(a, b) -> Result<Self>`     | Claims both pins and enables pull-ups. |
| `update() -> Option<Direction>` | Samples both channels.                 |
| `position() -> i32`             | Position in quarter steps.             |
| `reset()`                       | Sets the position to zero.             |
| `set_reverse(bool)`             | Inverts the reported direction.        |
| `state() -> &Encoder`           | Raw decoder.                           |

Divide the position by four to obtain the number of detents on a typical
mechanical encoder. Poll `update` from the main loop or from a timer tick; the
decoder tolerates a missed sample.

## See also

- [Buttons](button.md)
- [GPIO](gpio.md)
