# Buttons

## Synopsis

```rust
use una::{Button, Instant, Mode, Pin};

let button_pin = Pin::new(2, Mode::InputPullup)?;
let mut button = Button::new();

loop {
    let pressed = !button_pin.read();
    button.update(pressed, Instant::now().as_millis());

    if button.took_press() {
        toggle_led();
    }
}
```

## Description

`Button` is a pure debouncer: feed it the raw level and a millisecond timestamp.
It removes contact bounce, reports edges exactly once, and detects a long press.
It owns no pin and no timer, so the same type works with any input expander, any
time source, and on the host.

The module is enabled by the optional `button` feature.

## API

| Method                    | Description                        |
| ------------------------- | ---------------------------------- |
| `Button::new()`           | 20 ms debounce, 1 s hold time.     |
| `with_debounce(ms)`       | Custom debounce time.              |
| `set_hold_time(ms)`       | Custom long-press time.            |
| `update(pressed, now_ms)` | Feeds the raw level and the clock. |
| `is_pressed() -> bool`    | Debounced level.                   |
| `held_ms(now_ms) -> u32`  | Time since the press, or zero.     |
| `took_press() -> bool`    | One-shot press event.              |
| `took_release() -> bool`  | One-shot release event.            |
| `took_hold() -> bool`     | One-shot long-press event.         |
| `reset()`                 | Clears the state and events.       |

A `true` level means the button is pressed. The timestamp uses wrapping
arithmetic, so the 32-bit millisecond counter can overflow safely.

Read the pin with `!pin.read()` when the internal pull-up is enabled. The
timestamp is any millisecond source: `Instant::now().as_millis()` when the
`timer` feature is enabled, a protocol tick, or the main loop counter.

## Example

```rust
use una::Button;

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
