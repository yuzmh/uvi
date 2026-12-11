# Encoders

## Synopsis

```rust
use una::{Encoder, Mode, Pin};

let a = Pin::new(2, Mode::InputPullup)?;
let b = Pin::new(3, Mode::InputPullup)?;
let mut encoder = Encoder::new();

loop {
    let delta = encoder.update(a.read(), b.read());

    if delta != 0 {
        adjust(delta);
    }
}
```

## Description

`Encoder` decodes a two-channel quadrature signal with a lookup table. Each valid
one-bit transition moves the position by one quarter step; a two-bit jump is
ignored because it means a sample was lost. The position therefore cannot drift
when the main loop misses a sample.

The decoder owns no pins: pass the two levels to `update`. This works with GPIO,
port expanders, or an interrupt service routine.

The module is enabled by the optional `encoder` feature and works on the host.

## API

| Method               | Description                 |
| -------------------- | --------------------------- |
| `Encoder::new()`     | Starts at position zero.    |
| `update(a, b) -> i8` | Returns `1`, `-1`, or `0`.  |
| `position() -> i32`  | Position in quarter steps.  |
| `reset()`            | Sets the position to zero.  |
| `set_reverse(bool)`  | Inverts the reported delta. |

Divide the position by four to obtain the number of detents on a typical
mechanical encoder. The delta is already signed and can drive a menu directly.

## Example

```rust
use una::{Encoder, Mode, Pin};

let a = Pin::new(2, Mode::InputPullup)?;
let b = Pin::new(3, Mode::InputPullup)?;
let mut encoder = Encoder::new();

let delta = encoder.update(a.read(), b.read());

if delta > 0 {
    next_item();
} else if delta < 0 {
    previous_item();
}
```

## See also

- [Buttons](button.md)
- [GPIO](gpio.md)
