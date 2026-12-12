# Power

## Synopsis

```rust
use uvi::{Peripheral, Power, SleepMode};

Power::set(Peripheral::Adc, true);
Power::sleep(SleepMode::PowerDown);
```

## Description

`Power` controls AVR sleep modes and peripheral power reduction.

## Types

### `SleepMode`

| Variant             | Meaning                                                 |
| ------------------- | ------------------------------------------------------- |
| `Idle`              | Stops the CPU clock; peripherals continue.              |
| `AdcNoiseReduction` | Stops the CPU and I/O clock to reduce ADC noise.        |
| `PowerDown`         | Stops all clocks except asynchronous wake sources.      |
| `PowerSave`         | Stops the main clock but keeps Timer2 running.          |
| `Standby`           | Stops the main clock; crystal oscillator keeps running. |
| `ExtendedStandby`   | Standby with Timer2 running.                            |

### `Peripheral`

`Peripheral` declares every power-reduction gate known to the framework. A
variant that the selected MCU does not implement is accepted and ignored; the
call is a no-op.

| MCU                    | Gated peripherals                                                                         |
| ---------------------- | ----------------------------------------------------------------------------------------- |
| ATmega328P             | `Adc`, `Usart0`, `Spi`, `Timer0`, `Timer1`, `Timer2`, `Twi`                               |
| ATmega328PB            | `Adc`, `Usart0`, `Usart1`, `Spi`, `Timer0`, `Timer1`, `Timer2`, `Timer3`, `Timer4`, `Twi` |
| ATmega2560             | `Adc`, `Usart0`..`Usart3`, `Spi`, `Timer0`..`Timer5`, `Twi`                               |
| ATmega32U4, ATmega16U4 | `Adc`, `Usart1`, `Spi`, `Timer0`, `Timer1`, `Timer3`, `Timer4`, `Twi`, `Usb`              |
| ATmega32U2, ATmega16U2 | `Usart1`, `Spi`, `Timer0`, `Timer1`, `Usb`                                                |
| ATmega1284P            | `Adc`, `Usart0`, `Usart1`, `Spi`, `Timer0`..`Timer3`, `Twi`                               |
| ATtiny85, ATtiny84     | `Adc`, `Timer0`, `Timer1`                                                                 |
| ATtiny88               | `Adc`, `Spi`, `Twi`, `Timer0`, `Timer1`                                                   |

## Methods

| Method                         | Description                               |
| ------------------------------ | ----------------------------------------- |
| `Power::sleep(SleepMode)`      | Sets the sleep mode and executes `SLEEP`. |
| `Power::set(Peripheral, bool)` | Sets or clears a power-reduction bit.     |

`set(peripheral, true)` removes power from the peripheral. `false` restores it.
A peripheral that the selected MCU does not have is ignored. Do not access a
peripheral while its power is removed.

## Sleep contract

The caller must:

- enable the interrupt or event that should wake the MCU;
- enable global interrupts;
- ensure the selected sleep mode keeps the wake source clocked.

`Power::sleep` sets the sleep-enable bit, executes `SLEEP`, then clears the
enable bit after wake-up. The selected mode remains in `SMCR`.

## Example

```rust
use uvi::{Peripheral, Power, SleepMode};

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
