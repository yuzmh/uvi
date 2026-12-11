# Power

## Synopsis

```rust
use una::{Peripheral, Power, SleepMode};

Power::set(Peripheral::Adc, true);
Power::sleep(SleepMode::PowerDown);
```

## Description

`Power` controls AVR sleep modes and peripheral power reduction.

## Types

### `SleepMode`

| Variant | Meaning |
| --- | --- |
| `Idle` | Stops the CPU clock; peripherals continue. |
| `AdcNoiseReduction` | Stops the CPU and I/O clock to reduce ADC noise. |
| `PowerDown` | Stops all clocks except asynchronous wake sources. |
| `PowerSave` | Stops the main clock but keeps Timer2 running. |
| `Standby` | Stops the main clock; crystal oscillator keeps running. |
| `ExtendedStandby` | Standby with Timer2 running. |

### `Peripheral`

Always available: `Adc`, `Spi`, `Twi`, `Timer0`, `Timer1`.

| Device | Additional variants |
| --- | --- |
| ATmega328P | `Usart0`, `Timer2` |
| ATmega2560 | `Usart0`, `Timer2`, `Timer3`, `Timer4`, `Timer5`, `Usart1`, `Usart2`, `Usart3` |
| ATmega32U4 | `Timer3`, `Timer4`, `Usart1` |

## Methods

| Method | Description |
| --- | --- |
| `Power::sleep(SleepMode)` | Sets the sleep mode and executes `SLEEP`. |
| `Power::set(Peripheral, bool)` | Sets or clears a power-reduction bit. |

`set(peripheral, true)` removes power from the peripheral. `false` restores it.
Do not access a peripheral while its power is removed.

## Sleep contract

The caller must:

- enable the interrupt or event that should wake the MCU;
- enable global interrupts;
- ensure the selected sleep mode keeps the wake source clocked.

`Power::sleep` sets the sleep-enable bit, executes `SLEEP`, then clears the
enable bit after wake-up. The selected mode remains in `SMCR`.

## Example

```rust
use una::{Peripheral, Power, SleepMode};

fn enter_low_power() {
    Power::set(Peripheral::Adc, true);
    Power::sleep(SleepMode::PowerDown);
}
```

## Notes

- `PowerDown` stops the main clock; only external interrupts, TWI address match,
  or the watchdog can wake the MCU.
- Some peripherals need settling time after power is restored.
- There is no runtime clock-tree configuration.

## See also

- [Watchdog](watchdog.md)
- [Interrupts](interrupts.md)
- [Features and support](features.md)
