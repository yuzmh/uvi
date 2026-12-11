# Capability matrix

This page is the factual capability matrix for `una` on its two supported
MCUs: the ATmega328P (Arduino Uno) and the ATmega2560 (Arduino Mega 2560).
Hardware-facing modules are compiled only for `target_arch = "avr"`. Pure
types (`Time`, `Frequency`, `Baud`, `Voltage`, `Current`, the unit `Power`
re-exported as `ElectricPower`, `Percent`, `Bytes`, `Units`, `Error`, `Result`,
`Schedule`) are always available and are host-testable.

Status values used below:

| Status | Meaning |
| --- | --- |
| `implemented` | The public API exists and is part of the normal build. |
| `implemented with AVR limits` | The public API exists, but the AVR hardware or the current AVR-specific implementation constrains it. |
| `not applicable on ATmega328P/2560` | The MCU cannot provide the capability. No working API is claimed. |
| `future` | The hardware could support it, or a feature/stub exists, but the framework does not implement it yet. |

## 1. Public capability matrix

### 1.1 Build and MCU selection

| Capability | Status | Exact module / type / feature |
| --- | --- | --- |
| Select ATmega328P | `implemented` | Cargo feature `atmega328p`; forwarded by `una` to `una-core`, `una-hal`, and `una-macros` |
| Select ATmega2560 | `implemented` | Cargo feature `atmega2560`; forwarded the same way |
| Require an MCU feature | `implemented` | `crates/una/src/lib.rs` and `crates/hal/src/lib.rs` emit `compile_error!` when neither MCU feature is selected |
| Default feature set | `implemented` | `default = ["gpio", "delay", "clock"]` in `crates/una/Cargo.toml` |
| Feature forwarding | `implemented` | `una` forwards each driver feature to `una-core`; `una-core` forwards the corresponding raw module to `una-hal` |
| `flash` feature | `future` | Declared in all three manifests and gated in `una-core::flash` / `una-hal::flash`, but no `Flash` type exists; enabling it in `una` currently fails to compile |

Selecting both MCU features is not supported. The facade/HAL only reject the
"neither" case explicitly; selecting both produces duplicate definitions in
`una-hal` (`PIN_COUNT`, `PIN_B`, `PIN_C`, `PIN_D`, `map`). The macro crate
rejects both for `#[irq]`.

### 1.2 GPIO

Public facade: `una::{Pin, Mode}`. Core: `una_core::gpio`. HAL:
`una_hal::gpio`. Feature: `gpio`.

| Capability | Status | Exact API / note |
| --- | --- | --- |
| Claim a pin and configure its mode | `implemented` | `Pin::new(number: u8, mode: Mode) -> Result<Self>`; `Pin` is move-only and releases its ownership bit on `Drop` |
| Board pin number | `implemented` | `Pin::number() -> u8`; numbers are Arduino header numbers, not port numbers |
| Input mode | `implemented` | `Mode::Input`; DDR = 0, PORT = 0 (high impedance) |
| Push-pull output mode | `implemented` | `Mode::Output`; DDR = 1, PORT = 0 (starts low) |
| Input with pull-up | `implemented with AVR limits` | `Mode::InputPullup`; DDR = 0, PORT = 1; uses the internal pull-up only |
| Input with pull-down | `not applicable on ATmega328P/2560` | `Mode::InputPulldown`; `una_hal::gpio::configure` returns `false` and `Pin::mode` returns `Error::UnsupportedMode` |
| Open-drain output | `implemented with AVR limits` | `Mode::OutputOpenDrain`; emulated by switching DDR between 0 (released) and 1 with PORT = 0 (driven low) |
| Open-drain output with pull-up | `implemented with AVR limits` | `Mode::OutputOpenDrainPullup`; released state is DDR = 0, PORT = 1; driven-low state is DDR = 1, PORT = 0 |
| Drive high | `implemented` | `Pin::high()`; open-drain modes release the line, with pull-up for `OutputOpenDrainPullup` |
| Drive low | `implemented` | `Pin::low()`; open-drain modes actively pull the line low |
| Write a level | `implemented` | `Pin::write(high: bool)` |
| Read a level | `implemented` | `Pin::read() -> bool`; reads `PINx` |
| Toggle | `implemented` | `Pin::toggle()`; push-pull/input use the atomic `PINx` toggle register, open-drain switches between released and driven-low |
| Change mode | `implemented` | `Pin::mode(mode: Mode) -> Result<()>`; on unsupported mode the previous mode stays active |
| Read back the last applied mode | `implemented` | `Pin::get_mode() -> Mode`; this is the mode cached by the handle, not a hardware readback |
| Pull-up control | `implemented with AVR limits` | There is no separate pull method; pull-up is selected through `Mode::InputPullup` / `Mode::OutputOpenDrainPullup` |
| Pull-down control | `not applicable on ATmega328P/2560` | No internal pull-down; use an external resistor |
| Output speed / slew-rate control | `not applicable on ATmega328P/2560` | AVR GPIO drivers have fixed electrical characteristics and no speed register |
| Output drive-strength control | `not applicable on ATmega328P/2560` | AVR GPIO drivers have fixed drive strength and no drive-strength register |
| Pin-change / external interrupt helper | `future` | The vectors are reachable through `#[irq(NAME)]` and the PAC, but there is no high-level GPIO interrupt API |

### 1.3 Typed units

Facade re-exports:
`una::{Time, Frequency, Baud, Voltage, Current, ElectricPower, Percent, Bytes, Units}`.
Core re-exports: `una_core::{Time, Frequency, Baud, Voltage, Current, Power, Percent, Bytes}`.
The definitions live in the private `crates/core/src/unit.rs` and
`crates/core/src/elec.rs` modules.

| Capability | Status | Exact API / note |
| --- | --- | --- |
| Nanoseconds / microseconds / milliseconds / seconds | `implemented` | `Time::from_ns`, `from_us`, `from_ms`, `from_secs`; `Units::{ns, us, ms, s}`; `Time` stores whole microseconds and rounds sub-microsecond input up |
| Hertz / kilohertz / megahertz | `implemented` | `Frequency::from_hz`, `from_khz`, `from_mhz`; `Units::{hz, khz, mhz}` |
| Baud | `implemented` | `Baud::from_baud`; `Units::baud` |
| Microvolts / millivolts / volts | `implemented` | `Voltage::from_uv`, `from_mv`, `from_v`; `Units::{uv, mv, v}` |
| Microamperes / milliamperes / amperes | `implemented` | `Current::from_ua`, `from_ma`, `from_a`; `Units::{ua, ma, a}` |
| Microwatts / milliwatts / watts | `implemented` | `Power::from_uw`, `from_mw`, `from_w`; `Units::{uw, mw, w}`; the facade re-exports the unit as `una::ElectricPower` to avoid a name clash with the `una::Power` peripheral |
| Percent | `implemented` | `Percent::new`, `Percent::ZERO`, `Percent::FULL`; `Units::percent`; values above 100 are clamped |
| Bytes / kibibytes / mebibytes | `implemented` | `Bytes::from_bytes`, `from_kib`, `from_mib`; `Units::{bytes, kib, mib}`; binary multiples (1024 / 1,048,576) |
| Unit extension trait | `implemented` | `Units` is implemented for `u32` only; other integer widths need an explicit constructor |
| Saturating conversions | `implemented` | Conversions saturate instead of overflowing; `Time` nanoseconds round up so delays are never shorter than requested |

### 1.4 Time and scheduling

| Capability | Status | Exact module / type / feature |
| --- | --- | --- |
| Blocking delay | `implemented with AVR limits` | `una::delay(Time)` / `una_core::delay::delay`; feature `delay`; busy-waits via `una_hal::delay::delay_us`, microsecond granularity, interrupts stay enabled |
| Monotonic instant | `implemented with AVR limits` | `una_core::timer::Instant`; feature `timer`; 1 ms resolution from the Timer0 millisecond counter, wraps after about 49.7 days |
| Software timer | `implemented with AVR limits` | `una_core::timer::Timer`; feature `timer`; `every`, `after`, `ready`, `reset`, `stop`, `get_period`, `set_period`; 1 ms resolution, sub-millisecond periods round up |
| Hardware timer | `implemented with AVR limits` | `una_core::timer::HwTimer`; feature `timer`; uses 16-bit Timer1 as a plain counter with `new`, `freq`, `get_freq`, `start`, `stop`, `reset`, `count`; no compare, capture, or interrupt API |
| Scheduler primitive | `implemented` | `una_core::Schedule`; host-tested; not re-exported by the `una` facade |
| CPU clock information | `implemented with AVR limits` | `una_core::clock::Clock`; feature `clock`; `cpu()`, `bus()`, `cycles_per_us()`; compile-time `CPU_HZ` |
| Runtime clock switching / calibration | `future` | The clock source is fuse-selected and fixed at run time; the AVR clock prescaler can be changed at run time through `CLKPR`, but `una` exposes no API for it |

`HwTimer` and Timer1 PWM share Timer1. The conflict is documented but not
enforced by the type system; callers must avoid using both at the same time.
Timer0 PWM is rejected with `Error::Conflict` when the `timer` feature is
enabled because Timer0 is the millisecond time base.

### 1.5 Communication

| Capability | Status | Exact module / type / feature |
| --- | --- | --- |
| UART | `implemented with AVR limits` | `una_core::uart::Uart`; feature `uart` (implies `gpio`); 8N1 asynchronous, blocking, no interrupts, no receive buffer; USART0 on both MCUs, USART1..3 on the ATmega2560 |
| UART baud-rate change | `implemented with AVR limits` | `Uart::baud(Baud)`; `U2X` is always zero, `UBRR` is 12-bit, and the change must not race a frame |
| UART receive error reporting | `implemented` | `Uart::read` / `try_read` map overrun, framing, and parity flags to `Error::Overrun`, `Error::Framing`, `Error::Parity` |
| UART hardware flow control | `not applicable on ATmega328P/2560` | No RTS/CTS handling is implemented; the AVR USART has no dedicated flow-control pins |
| SPI master | `implemented with AVR limits` | `una_core::spi::{Spi, SpiPins, SpiMode}`; feature `spi` (implies `gpio`); single SPI peripheral, MSB-first, blocking, modes 0..3, manual chip select |
| SPI slave | `future` | The driver is master-only; the AVR SPI peripheral can act as a slave, but no API exists |
| SPI clock selection | `implemented with AVR limits` | `Spi::freq(Frequency)`; chooses the fastest prescaler not exceeding the request; minimum is `CPU_HZ / 128` |
| I2C / TWI master | `implemented with AVR limits` | `una_core::i2c::I2c`; feature `i2c` (implies `gpio`); blocking 7-bit master, `write`, `read`, `write_read`, up to 400 kHz |
| I2C pull-ups | `implemented with AVR limits` | External pull-ups are required; the internal AVR pull-ups are not enabled |
| I2C timeout behavior | `implemented` | Every hardware-status wait is bounded; a stuck bus returns `Error::Timeout` instead of hanging |
| I2C slave | `future` | The driver is master-only; the AVR TWI peripheral can act as a slave, but no API exists |

### 1.6 Analog, PWM, non-volatile memory, and system

| Capability | Status | Exact module / type / feature |
| --- | --- | --- |
| ADC | `implemented with AVR limits` | `una_core::adc::Adc`; feature `adc` (implies `gpio`); 10-bit, single-ended, `AVcc` reference, `/128` clock, blocking, right-adjusted sample |
| ADC reference selection | `future` | The driver hard-codes `AVcc`; the AVR has internal reference selections, but no API exposes them |
| ADC differential / free-running / interrupt modes | `future` | Only single-ended blocking conversions are exposed; the AVR ADC has additional modes that are not wrapped |
| PWM | `implemented with AVR limits` | `una_core::pwm::Pwm`; feature `pwm` (implies `gpio`); 8-bit timers use phase-correct PWM with fixed `TOP = 255`; 16-bit timers use fast PWM mode 14 with `ICR` as `TOP`; non-inverting output only |
| PWM frequency sharing | `implemented` | All channels of a timer share one frequency; a conflicting request returns `Error::Conflict` |
| PWM duty cycle | `implemented` | `Pwm::duty(Percent)`; 0..100 percent, converted to the timer's compare value |
| PWM start / stop | `implemented` | `Pwm::start` connects the compare output; `Pwm::stop` disconnects it; `Drop` disconnects and releases the timer when the last channel is gone |
| DAC | `not applicable on ATmega328P/2560` | Neither MCU has a digital-to-analog converter; no `Dac` type or `dac` feature exists |
| EEPROM | `implemented with AVR limits` | `una_core::eeprom::Eeprom`; feature `eeprom`; 1024 bytes on the ATmega328P, 4096 bytes on the ATmega2560; byte `read`, `write`, `update`; blocking erase-and-write cycle (about 3.4 ms) |
| EEPROM block access | `future` | Only byte access is exposed; a block helper or interrupt-driven API could be added |
| EEPROM interrupt-driven writes | `future` | The driver polls the controller and blocks; it does not use the EEPROM-ready interrupt |
| Flash program memory | `future` | `una_core::flash` and `una_hal::flash` are doc-only stubs; no `Flash` type; the `flash` feature is declared but `una::Flash` is unresolved; `SPM` must execute from the boot loader section |
| Watchdog | `implemented with AVR limits` | `una_core::watchdog::Watchdog`; feature `watchdog`; reset output only, nominal 16 ms..8 s from the uncalibrated 128 kHz oscillator |
| Watchdog interrupt mode | `future` | `start`, `timeout`, and `set` preserve an existing `WDIE` bit, but there is no API to enable or handle watchdog interrupts |
| Sleep modes | `implemented with AVR limits` | `una_core::power::{Power, SleepMode}`; feature `power`; `Idle`, `AdcNoiseReduction`, `PowerDown`, `PowerSave`, `Standby`, `ExtendedStandby` map to `SMCR` values |
| Peripheral clock gating | `implemented with AVR limits` | `Power::set(Peripheral, bool)`; feature `power`; uses `PRR` on the ATmega328P and `PRR0`/`PRR1` on the ATmega2560 |
| RTC / calendar | `not applicable on ATmega328P/2560` | No dedicated RTC peripheral. Timer2 has an asynchronous oscillator input (TOSC1/TOSC2) and could count a 32.768 kHz crystal, but no RTC API or calendar exists; Timer2 is also used for PWM |
| Hardware RNG | `not applicable on ATmega328P/2560` | No hardware random-number generator or entropy source; no `Rng` type or `rng` feature |
| DMA | `not applicable on ATmega328P/2560` | No DMA controller; data transfers are CPU-driven and blocking |
| CAN | `not applicable on ATmega328P/2560` | No CAN controller; no `Can` type or `can` feature |
| USB | `not applicable on ATmega328P/2560` | No USB controller or PHY; no USB stack |

### 1.7 Entry points, interrupts, and escape hatches

| Capability | Status | Exact module / type / feature |
| --- | --- | --- |
| `#[setup]` | `implemented` | `una::setup`; renames the function to `__una_setup`; must live in the same module as `#[update]`; no arguments, generics, `async`, `const`, `unsafe`, or explicit visibility |
| `#[update]` | `implemented` | `una::update`; supports `fn update()` and `fn update(state: &mut T)`; emits `main` in `.init9`, calls setup, enables interrupts, and loops |
| `#[main]` | `implemented` | `una::main`; manual `fn() -> !` or `unsafe fn() -> !` entry point in `.init9`; does not enable interrupts |
| `#[irq(NAME)]` | `implemented with AVR limits` | `una::irq`; resolves `NAME` against the selected MCU vector table and emits an `extern "avr-interrupt"` wrapper named `__vector_N`; firmware needs `#![feature(abi_avr_interrupt)]` |
| `#[trap]` | `not applicable on ATmega328P/2560` | `una::trap`; always a compile error because classic AVR has no CPU trap/exception mechanism |
| `#[ram]` | `not applicable on ATmega328P/2560` | `una::ram`; always a compile error because classic AVR executes code from flash, not general SRAM |
| Global interrupt control | `implemented` | `una::irq::{enable, disable, are_enabled, free}`; AVR `SREG`/`sei`/`cli` |
| Critical sections | `implemented` | `una::irq::free(|| { ... })`; saves and restores the previous interrupt state |
| PAC access | `implemented` | `una::pac` re-exports `una_hal::pac::device`, which is the selected `avr-device` module |
| `Error` / `Result` | `implemented` | `una::{Error, Result}`; one-byte `repr(u8)` error enum, no strings or allocation |
| Pin ownership errors | `implemented` | `Error::InvalidPin`, `Error::PinInUse`, `Error::UnsupportedMode` |
| Peripheral errors | `implemented` | `Error::{InvalidBaud, InvalidFrequency, InvalidAddress, InvalidArgument, Conflict, Busy, Timeout, Overrun, Framing, Parity, Nack, OutOfRange, Unsupported, WouldBlock}` |

### 1.8 Feature summary

| Feature | Default | Public names | Status |
| --- | --- | --- | --- |
| `gpio` | yes | `Pin`, `Mode` | `implemented` |
| `delay` | yes | `delay` | `implemented with AVR limits` |
| `clock` | yes | `Clock` | `implemented with AVR limits` |
| `timer` | no | `Instant`, `Timer`, `HwTimer` | `implemented with AVR limits` |
| `uart` | no | `Uart` | `implemented with AVR limits` |
| `spi` | no | `Spi`, `SpiPins`, `SpiMode` | `implemented with AVR limits` |
| `i2c` | no | `I2c` | `implemented with AVR limits` |
| `adc` | no | `Adc` | `implemented with AVR limits` |
| `pwm` | no | `Pwm` | `implemented with AVR limits` |
| `eeprom` | no | `Eeprom` | `implemented with AVR limits` |
| `flash` | no | none; `una::Flash` is unresolved | `future` |
| `watchdog` | no | `Watchdog` | `implemented with AVR limits` |
| `power` | no | `Power`, `SleepMode`, `Peripheral` | `implemented with AVR limits` |
| `atmega328p` | no | MCU selection | `implemented` |
| `atmega2560` | no | MCU selection | `implemented` |

`uart`, `spi`, `i2c`, `adc`, and `pwm` enable `gpio`. The `uart`, `spi`, and
`i2c` drivers fall back to `una_hal::clock::CPU_HZ` when the `clock` feature is
disabled.

## 2. Pin modes

`Mode` is defined in `una_core::gpio` and re-exported as `una::Mode`.

| Mode | DDRx | PORTx | AVR behavior | Status |
| --- | --- | --- | --- | --- |
| `Input` | 0 | 0 | High-impedance input | `implemented` |
| `Output` | 1 | 0 | Push-pull output, starts low | `implemented` |
| `InputPullup` | 0 | 1 | Input with the internal pull-up enabled | `implemented with AVR limits` |
| `InputPulldown` | not programmed | not programmed | No internal pull-down; configuration is rejected | `not applicable on ATmega328P/2560` |
| `OutputOpenDrain` | 0 / 1 | 0 / 0 | Released (high impedance) or driven low; emulated open-drain | `implemented with AVR limits` |
| `OutputOpenDrainPullup` | 0 / 1 | 1 / 0 | Released through the internal pull-up or driven low; emulated open-drain | `implemented with AVR limits` |

`InputPulldown` is the only mode that is accepted by the `Mode` enum but not by
the hardware. `Pin::mode(Mode::InputPulldown)` returns
`Error::UnsupportedMode`, and the previous mode stays active. During
`Pin::new(..., Mode::InputPulldown)`, the temporary `Pin` is dropped after the
error, so the ownership claim is released again.

Open-drain is not a dedicated AVR driver. It is emulated by switching the pin
between output-low (`DDR = 1`, `PORT = 0`) and high-impedance (`DDR = 0`,
`PORT = 0`, or `PORT = 1` for the pull-up variant). `OutputOpenDrain` therefore
needs an external pull-up to produce a high level. `toggle` checks the current
direction: an open-drain pin that is currently an output is released, and a
released pin is driven low.

`Pin::get_mode` returns the last mode applied through that handle. It does not
read the hardware registers back.

There is no separate API for pull, speed, or drive. Pull-up is part of the mode;
pull-down, slew rate, and drive strength are fixed or unavailable on these
MCUs.

## 3. Absent capabilities

### DAC

Neither the ATmega328P nor the ATmega2560 has a digital-to-analog converter.
The framework exposes only the ADC. There is no `Dac` type, no `dac` feature,
and no PWM-to-analog conversion helper.

### RTC / calendar

There is no dedicated real-time-clock or calendar peripheral. Timer2 has
asynchronous oscillator inputs (TOSC1/TOSC2) and can count a 32.768 kHz watch
crystal, but no RTC API or calendar arithmetic exists, and Timer2 is also used
for PWM. A software RTC on Timer2 would be a future addition, not a current
capability.

### Hardware RNG

Neither MCU has a hardware random-number generator or a dedicated entropy
source. There is no `Rng` type and no `rng` feature. Any randomness must come
from software or an external device.

### DMA

Neither MCU has a DMA controller. UART, SPI, I2C, ADC, and EEPROM transfers are
CPU-driven; the serial drivers are blocking and use no interrupts. PWM is
generated by timer hardware, but there is no DMA. There is no `Dma` type and no
`dma` feature.

### CAN

Neither MCU has a CAN controller. There is no `Can` type, no `can` feature, and
no external transceiver abstraction.

### USB

Neither MCU has a USB controller or PHY. There is no USB device/host stack and
no `Usb` type or `usb` feature.

### Flash program memory

The AVR can read program memory with `LPM`/`ELPM` and write it with `SPM`, but
`SPM` must execute from the boot loader section and depends on the boot
section/fuse configuration. The repository has only doc-comment stubs in
`crates/core/src/flash.rs` and `crates/hal/src/flash.rs`; there is no `Flash`
type and the `flash` feature is not buildable through the facade. Flash support
is therefore `future`.

### GPIO speed and drive strength

AVR GPIO output drivers have fixed slew rates and drive strengths. There are no
registers to select a speed, slew rate, or drive current, so those parts of the
usual GPIO capability set are not applicable.

### GPIO pull-down

There is no internal pull-down resistor. `Mode::InputPulldown` exists in the
public enum for API completeness, but it returns `Error::UnsupportedMode`.
External pull-down resistors are required.

### Runtime clock control

The clock source is selected by fuses and is fixed at run time. The AVR clock
prescaler can be changed at run time through `CLKPR`, but `una` exposes no API
for it. `una` reads `UNA_F_CPU` at build time (default 16 MHz) and exposes it
through `Clock::cpu()`. There is no runtime PLL, prescaler, or calibration API;
changing the clock source requires fuse programming and a reset.

## 4. Future MCU readiness

`una-core` is deliberately split from `una-hal` so another architecture can be
added behind the same high-level API. The following raw modules must exist in
`una-hal` and expose the same small, integer-based operations. The "current AVR
assumption" column lists what is AVR-shaped today and must be generalized or
reimplemented.

| HAL module | Required surface | Current AVR assumption |
| --- | --- | --- |
| `gpio` | `PIN_COUNT`, `map(number) -> Option<Pin>`, `configure(pin, Config) -> bool`, `read_pin`, `write_pin`, `toggle`, `is_output`, `release`, `drive_low` | Port base addresses `PINx`/`DDRx`/`PORTx`, one-hot masks, Arduino header numbers, 20/70 pins |
| `clock` | `CPU_HZ`, `cycles_per_us()` | Generated from `UNA_F_CPU` at build time; fuse-selected AVR clock |
| `delay` | `delay_us(u32)` | `avr_device::asm::delay_cycles`; chunked 60,000 us busy-wait |
| `timer` | `millis()`, Timer0 ISR, `hw_new`, `hw_set_freq`, `hw_start`, `hw_stop`, `hw_reset`, `hw_count` | Timer0 CTC compare-match A as the millisecond source; Timer1 as the 16-bit hardware counter |
| `uart` | `pins(id)`, `init`, `set_baud`, `available`, `read`, `status`, `write`, `flush`, `disable`, status-bit constants | 8N1, `U2X = 0`, 12-bit `UBRR`, USART0 on both MCUs, USART1..3 on the ATmega2560 |
| `spi` | `init`, `set_clock`, `set_mode`, `transfer`, `disable` | Single SPI, MSB-first, `SPR`/`SPI2X` prescaler bits |
| `i2c` | `init`, `disable`, `start`, `stop`, `send_address`, `send_byte`, `receive_byte`, `data`, raw status constants | Single TWI, 7-bit addresses, `TWBR`/`TWPS`, AVR status codes `0x08..0x58`, bounded wait |
| `adc` | `map(pin) -> Option<channel>`, `init`, `select`, `disable`, `read` | `AVcc` reference, `/128` clock, 10-bit right-adjusted result, `DIDR` digital-input disable |
| `pwm` | `map(pin) -> Option<(timer, channel)>`, `is_wide`, `configure`, `set_duty`, `set_com`, `stop` | 8-bit phase-correct `TOP = 255`; 16-bit fast PWM mode 14 with `ICR` as `TOP`; timer numbering 0..5; timer-wide frequency |
| `eeprom` | `capacity`, `ready`, `wait_ready`, `read`, `write` | 1024/4096 bytes, `EEMPE`/`EEPE` timed sequence, roughly 3.4 ms blocking cycle |
| `flash` | `capacity`, read, write/erase, busy/ready | Doc-only stub today; AVR `LPM`/`ELPM` and boot-section `SPM` would be the model |
| `watchdog` | `read`, `config`, `set`, `feed`, `WDE`, `WDCE`, `WDIE` | `WDTCSR` timed unlock sequence, 128 kHz nominal oscillator, 16 ms..8 s prescaler table |
| `power` | `sleep(mode)`, `set_pr0(mask, enabled)`, `set_pr1(mask, enabled)` | `SMCR` sleep-mode values, `PRR`/`PRR0`/`PRR1` masks |
| `irq` | `enable`, `disable`, `are_enabled`, `free` | AVR `SREG`, `sei`, `cli`; critical sections save/restore the status register |
| `pac` | Selected device register definitions | Re-export of `avr_device::atmega328p` or `avr_device::atmega2560` |

### High-level pieces that are currently AVR-shaped

- **Timer and PWM models.** `una-core/src/timer.rs` assumes Timer0 is the
  millisecond source and Timer1 is `HwTimer`. `una-core/src/pwm.rs` assumes
  three or six AVR timers, the AVR prescaler list, 8-bit phase-correct PWM with
  `TOP = 255`, and 16-bit fast PWM mode 14 with `ICR` as `TOP`. The Timer0
  conflict with the millisecond source is hard-coded.
- **Pin maps.** `una-hal/src/gpio.rs` contains hard-coded AVR port addresses and
  Arduino header mappings. `una-hal/src/uart.rs::pins`,
  `una-hal/src/pwm.rs::map`, and `una-hal/src/adc.rs::map` contain MCU-specific
  pin tables. `una-core/src/spi.rs` and `una-core/src/i2c.rs` hard-code their
  `PIN_NUMBERS`.
- **Pin ownership.** `una-core/src/gpio.rs` sizes its ownership bitmap from
  `una_hal::gpio::PIN_COUNT` and assumes Arduino header numbers are dense.
- **Clock.** `una-hal/build.rs` writes `CPU_HZ` from `UNA_F_CPU`; the clock
  source is fuse-selected and there is no runtime source-selection API.
- **Power and watchdog.** `SleepMode` discriminants are `SMCR` values,
  `Peripheral` variants map to AVR `PRR` bits, and `Watchdog` assumes the AVR
  `WDTCSR` layout and 128 kHz oscillator.
- **UART, SPI, I2C, and ADC.** Their raw modules assume AVR register layouts,
  status codes, prescaler encodings, 8N1 framing, `AVcc`, and 10-bit
  right-adjusted ADC results.
- **Macros.** `#[update]` emits `main` in `.init9` and calls
  `una::irq::enable`; `#[setup]` is its paired one-time function; `#[main]`
  exports a manual `main` in `.init9` without enabling interrupts. `#[irq]`
  emits `extern "avr-interrupt"` wrappers and uses the AVR vector tables in
  `una-macros/src/vec.rs`. `#[trap]` and `#[ram]` are unconditional compile
  errors. These need architecture-specific implementations for a non-AVR
  target.
- **Feature selection.** `una`, `una-core`, `una-hal`, and `una-macros` each
  know the `atmega328p` and `atmega2560` feature names. A new MCU needs a
  feature, a PAC re-export, and a vector table.

### What is already portable

- The pure types in `una-core` (`Time`, `Frequency`, `Baud`, `Voltage`,
  `Current`, the unit `Power`, `Percent`, `Bytes`, `Units`, `Error`, `Result`,
  `Schedule`) are implemented in `unit.rs`, `elec.rs`, `err.rs`, and `sched.rs`.
  Those modules are private; the types are re-exported at the `una-core` root.
  They are pure Rust and host-tested.
- `Error`, `Result`, `Units`, `Time`, `Frequency`, `Baud`, `Voltage`,
  `Current`, `Power`, `Percent`, `Bytes`, and `Schedule` do not depend on AVR.
- The ownership and validation policy in `Pin`, `Uart`, `Spi`, `I2c`, `Adc`,
  `Pwm`, `Eeprom`, `Watchdog`, and `Power` can be reused if a new HAL preserves
  the same raw operations and error conventions.
- `Instant` and `Timer` can be reused if the new HAL provides a wrapping
  millisecond counter with the same `millis()` contract.

## 5. Validation

The following commands were run in this worktree and passed unless noted. The
AVR commands use the toolchain selected by `scripts/env.sh`
(`$HOME/.local/avr-toolchain/usr/bin` on this machine).

```sh
cargo fmt --all -- --check
cargo test -p una-core
cargo clippy --workspace --all-targets --all-features -- \
    -D warnings -W clippy::pedantic -W clippy::nursery
./scripts/check.sh
```

Results:

- `cargo fmt --all -- --check`: passed.
- `cargo test -p una-core`: passed; 8 tests in `tests/schedule.rs`, 5 tests in
  `tests/units.rs`, and 2 doctests.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings
  -W clippy::pedantic -W clippy::nursery`: passed.
- `./scripts/check.sh`: passed with `== all checks passed ==`. That script runs
  formatting, host tests, host clippy, AVR library builds for both MCUs, all
  examples, firmware-size checks, and QEMU smoke tests. Its full-driver builds
  use the feature set `gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,watchdog,power`;
  `flash` is absent from those builds.
- Targeted AVR builds excluding `flash` also passed:
  ```sh
  RUSTFLAGS="-C target-cpu=atmega328p" cargo build -p una --target avr-none \
      --release --no-default-features \
      -F atmega328p,gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,watchdog,power \
      -Zbuild-std=core

  RUSTFLAGS="-C target-cpu=atmega2560" cargo build -p una --target avr-none \
      --release --no-default-features \
      -F atmega2560,gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,watchdog,power \
      -Zbuild-std=core
  ```
- A build with `flash` was attempted and failed:
  ```sh
  RUSTFLAGS="-C target-cpu=atmega328p" cargo build -p una --target avr-none \
      --release --no-default-features -F atmega328p,flash -Zbuild-std=core
  ```
  Result: `error[E0432]: unresolved import una_core::flash::Flash`. This is a
  real gap, not a QEMU or toolchain limitation. Do not claim that `flash`
  works.
- A build with both MCU features was attempted and failed with duplicate
  definitions in `una-hal` (`PIN_COUNT`, `PIN_B`, `PIN_C`, `PIN_D`, `map`).
  Selecting exactly one MCU feature is required.

QEMU smoke output observed by `scripts/check.sh`:

| Machine | Firmware | Observed text |
| --- | --- | --- |
| `arduino-uno` | `examples/uno-serial` | `una` |
| `arduino-mega-2560-v3` | `examples/mega-serial` | `una mega` |
| `arduino-uno` | `examples/uno-irq` | `irq ready` |
| `arduino-uno` | `examples/uno-selftest` | `SELFTEST OK` |

### QEMU limitations

The QEMU `arduino-uno` and `arduino-mega-2560-v3` models are useful for
checking startup, UART output, GPIO writes, timer register programming, and
firmware size. They do not model GPIO readback, Timer0/Timer2 compare
interrupts, or general interrupt delivery reliably. `scripts/check.sh`
therefore checks UART banners and the `uno-selftest` stages rather than
claiming that the Timer0 interrupt ran in QEMU. `docs/arch.md` records that
interrupt entry points are verified separately in the ELF with
`avr-nm`/`avr-objdump`, and the scheduling logic is host-tested. Real-hardware
timing still requires a board.

In particular, `SELFTEST OK` proves that the firmware started, configured the
UART, wrote and toggled GPIO pins, created a PWM channel, and exercised the
`Timer`/`HwTimer` APIs. It does not prove GPIO readback, that the Timer0
compare interrupt fired, or that the PWM waveform is correct on a real board.
No hardware execution was performed for this document.

## 6. Known discrepancies

These are code/doc mismatches found while writing the matrix; the matrix above
uses the source as the source of truth.

1. **`flash` is declared but not implemented.** `crates/una/src/lib.rs`
   re-exports `una_core::flash::Flash`, but `crates/core/src/flash.rs` and
   `crates/hal/src/flash.rs` contain only module documentation. Enabling the
   `flash` feature fails with `E0432`. `README.md` omits `flash` from its
   optional-driver list, and `scripts/check.sh` never builds it.
2. **`pwm.rs` names the wrong feature.** `crates/core/src/pwm.rs` refers to a
   `time` feature in its module documentation and in the `Pwm::new` error
   documentation. The actual feature is `timer`.
3. **Selecting both MCUs is not cleanly rejected.** The facade and HAL only
   emit `compile_error!` when neither MCU feature is selected. Selecting both
   produces duplicate definitions in `una-hal` instead of a targeted error.
   The macro crate does reject both for `#[irq]`.
4. **`docs/hw.md` is slightly too broad about `InputPulldown` release.**
   `Pin::new(..., Mode::InputPulldown)` drops the temporary handle after the
   error, so the ownership claim is released. Calling `Pin::mode` on an
   existing handle leaves the previous mode active and keeps the pin claimed.
   The hardware document says "the pin is released again before the error is
   returned," which is only accurate for construction.
