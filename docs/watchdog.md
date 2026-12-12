# Watchdog

## Synopsis

```rust
use uvi::{Units, Watchdog};

let mut wdt = Watchdog::new(2.s())?;
wdt.start();
wdt.feed();
wdt.stop();
```

## Description

`Watchdog` controls the independent watchdog timer. The watchdog resets the MCU
when it is enabled and not fed within the configured timeout. It runs from the
independent 128 kHz oscillator and continues in sleep modes.

The value returned by `new` is configured but not started.

## Methods

| Method                                       | Description                                        |
| -------------------------------------------- | -------------------------------------------------- |
| `Watchdog::new(timeout) -> Result<Watchdog>` | Selects a timeout without starting.                |
| `start()`                                    | Enables the reset output.                          |
| `feed()`                                     | Restarts the countdown with the `WDR` instruction. |
| `stop()`                                     | Disables reset and interrupt mode.                 |
| `get_timeout() -> Time`                      | Returns the nominal timeout.                       |
| `timeout(Time) -> Result<()>`                | Changes the timeout, preserving running state.     |

## Timeouts

| Nominal timeout |
| --------------- |
| 16 ms           |
| 32 ms           |
| 64 ms           |
| 125 ms          |
| 250 ms          |
| 500 ms          |
| 1 s             |
| 2 s             |
| 4 s             |
| 8 s             |

The smallest supported timeout that is at least the requested duration is
selected. Zero selects 16 ms. Values above 8 s return
`Error::InvalidArgument`.

The watchdog oscillator is not calibrated. All timeouts are approximate; the
8 s setting is the most sensitive to supply voltage and temperature.

## Safety

Stopping the watchdog removes the only protection against a hung program. Do so
only when the system is deliberately quiescent or before a planned reset.

`stop` clears both the reset-enable and interrupt-enable bits. The timed
`WDCE`/`WDE` sequence runs inside a critical section.

## Example

```rust
use uvi::{Units, Watchdog};

fn run() -> uvi::Result<()> {
    let mut wdt = Watchdog::new(500.ms())?;
    wdt.start();

    loop {
        wdt.feed();
    }
}
```

## Notes

- `feed` is an optimization barrier; it is not reordered across memory accesses.
- The driver does not provide a watchdog interrupt handler.
- A reset caused by the watchdog is visible in `MCUSR` through the PAC.

## See also

- [Power](power.md)
- [Clock](clock.md)
- [Errors](errors.md)
