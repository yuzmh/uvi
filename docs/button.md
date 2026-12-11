# Buttons

## Synopsis

```rust
use una::{ButtonPin, Mode, Pin};

let button = Pin::new(2, Mode::InputPullup)?;
let mut button = ButtonPin::new(button)?;

loop {
    button.update();

    if button.took_press() {
        toggle_led();
    }
}
```

## Description

`Button` is a pure debouncer: feed it the raw level and a millisecond timestamp.
It removes contact bounce, reports edges exactly once, and detects a long press.

`ButtonPin` is the convenient wrapper: it claims a pin, enables the internal
pull-up, reads the pin, and uses `Instant::now()` for the timestamp. It requires
the `timer` feature.

Both types are part of the default `button` feature.

## `Button`

| Method                    | Description                          |
| ------------------------- | ------------------------------------ |
| `Button::new()`           | 20 ms debounce, 1 s hold time.       |
| `with_debounce(ms)`       | Custom debounce time.                |
| `set_hold_time(ms)`       | Custom long-press time.              |
| `update(pressed, now_ms)` | Feeds the raw level and the clock.   |
| `is_pressed() -> bool`    | Debounced level.                     |
| `held_ms(now_ms) -> u32`  | Time since the press, or zero.       |
| `took_press() -> bool`    | One-shot press event.                |
| `took_release() -> bool`  | One-shot release event.              |
| `took_hold() -> bool`     | One-shot long-press event.           |
| `reset()`                 | Clears the state and pending events. |

A `true` level means the button is pressed. The timestamp uses wrapping
arithmetic, so the 32-bit millisecond counter can overflow safely.

## `ButtonPin`

| Method                     | Description                             |
| -------------------------- | --------------------------------------- |
| `new(pin) -> Result<Self>` | Claims the pin and enables the pull-up. |
| `update()`                 | Samples the pin and the clock.          |
| `is_pressed() -> bool`     | Debounced level.                        |
| `took_press()`             | One-shot press event.                   |
| `took_release()`           | One-shot release event.                 |
| `took_hold()`              | One-shot long-press event.              |
| `held_ms() -> u32`         | Time since the press.                   |
| `state() -> &Button`       | Raw state machine.                      |

`ButtonPin` requires the `timer` feature in addition to `button`. Without it,
use `Button` with any millisecond source, for example a value computed by
`Instant::now().as_millis()` elsewhere in the loop.

## Example

```rust
use una::{Button, Units};

let mut button = Button::with_debounce(30);
button.set_hold_time(1_500);

let now = 0_u32;

button.update(true, now);
button.update(true, now + 30);
assert!(button.took_press());

button.update(true, now + 1_530);
assert!(button.took_hold());
```

## See also

- [GPIO](gpio.md)
- [Encoders](encoder.md)
- [Time](time.md)
