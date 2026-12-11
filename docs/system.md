# System

## Clock

```rust
use una::Clock;

let cpu = Clock::cpu();
let bus = Clock::bus();
let cycles = Clock::cycles_per_us();
```

The AVR clock source is selected by fuses. `una` exposes it as a compile-time
constant read from `UNA_F_CPU`, defaulting to 16 MHz. There is no runtime clock
tree configuration API.

## Watchdog

```rust
use una::{Units, Watchdog};

let mut wdt = Watchdog::new(2.s())?;
wdt.start();
wdt.feed();
wdt.stop();
```

Supported timeouts are 16, 32, 64, 125, 250, and 500 ms, and 1, 2, 4, and 8 s.
The smallest timeout at least as large as the request is selected. Values above
8 s return `Error::InvalidArgument`.

The watchdog uses the independent, uncalibrated 128 kHz oscillator. Timeouts are
approximate. `stop` disables both the reset output and interrupt mode.

## Power

```rust
use una::{Peripheral, Power, SleepMode};

Power::set(Peripheral::Adc, true);
Power::sleep(SleepMode::PowerDown);
```

Sleep modes: `Idle`, `AdcNoiseReduction`, `PowerDown`, `PowerSave`, `Standby`,
and `ExtendedStandby`.

`Power::set(peripheral, true)` sets the power-reduction bit and removes power
from the peripheral. `false` restores it.

Peripheral variants include `Adc`, `Spi`, `Twi`, `Usart0`, `Timer0`, `Timer1`,
and `Timer2`. The ATmega2560 also exposes `Timer3`, `Timer4`, `Timer5`,
`Usart1`, `Usart2`, and `Usart3`.

The caller must enable a wake source and global interrupts before sleeping.
