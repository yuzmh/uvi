# Hardware map

This page records the fixed pin and timer assignments used by the AVR HAL. All
numbers are Arduino header numbers.

## ATmega328P (Uno)

| Function | Pins |
| --- | --- |
| Digital 0..7 | PD0..PD7 |
| Digital 8..13 | PB0..PB5 |
| Analog A0..A5 | PC0..PC5 / digital 14..19 / ADC0..5 |
| UART0 | TX 1, RX 0 |
| SPI0 | SCK 13, MISO 12, MOSI 11, CS 10 |
| I2C0 | SDA 18, SCL 19 |
| PWM Timer0 | 5 (B), 6 (A) |
| PWM Timer1 | 9 (A), 10 (B) |
| PWM Timer2 | 3 (B), 11 (A) |

The 1 ms monotonic time base uses Timer0 compare-match A when the `timer`
feature is enabled. PWM channels on Timer0 are then rejected with
`Error::Conflict`.

## ATmega2560 (Mega 2560)

| Function | Pins |
| --- | --- |
| Digital 0..53 | PE0..PE1, PE4..PE5, PG5, PE3, PH3..PH6, PB4..PB7, PJ1..PJ0, PH1..PH0, PD3..PD0, PA0..PA7, PC7..PC0, PD7, PG2..PG0, PL7..PL0, PB3..PB0 |
| Analog A0..A15 | Digital 54..69 / ADC0..15 |
| UART0 | TX 1, RX 0 |
| UART1 | TX 18, RX 19 |
| UART2 | TX 16, RX 17 |
| UART3 | TX 14, RX 15 |
| SPI0 | SCK 52, MISO 50, MOSI 51, CS 53 |
| I2C0 | SDA 20, SCL 21 |
| PWM Timer0 | 4 (B), 13 (A) |
| PWM Timer1 | 11 (A), 12 (B) |
| PWM Timer2 | 9 (B), 10 (A) |
| PWM Timer3 | 5 (A), 2 (B), 3 (C) |
| PWM Timer4 | 6 (A), 7 (B), 8 (C) |
| PWM Timer5 | 46 (A), 45 (B), 44 (C) |

The 1 ms time base uses Timer0 compare-match A, so PWM pins 4 and 13 are
rejected when both `timer` and `pwm` are enabled. `HwTimer` uses Timer1; see
the PWM section for the shared-resource caveat.

## Pin modes

`Mode` exposes `Input`, `Output`, `InputPullup`, `InputPulldown`, `Analog`,
`OutputOpenDrain`, and `OutputOpenDrainPullup`. AVR has no internal pull-down,
so `InputPulldown` returns `Error::UnsupportedMode`. In `Pin::new` the failed
temporary handle releases the pin; in `Pin::mode` the previous mode stays active
and the pin remains owned. `Analog` disables the digital input buffer when the
`adc` feature is enabled and the pin has an ADC channel. Open-drain modes are
implemented by switching between output-low and high-impedance, optionally with
the internal pull-up. `toggle` switches an open-drain pin between those two
states.

## Flash

Flash reads use `LPM`/`ELPM` and are always available. Page erase and write use
`SPM` and are exposed as `unsafe`; classic AVR only permits `SPM` while running
from the boot-loader section. Page sizes are 128 bytes on the ATmega328P and
256 bytes on the ATmega2560.

## Not present on these MCUs

The ATmega328P and ATmega2560 have no DAC, RTC, hardware RNG, DMA controller,
CAN controller, or USB device controller. Those APIs are intentionally absent
from the compiled framework rather than emulated in software. Flash writing is
present but unsafe and boot-loader-only because `SPM` is restricted to the boot
section.

## Clock

The AVR clock is selected by fuses and is fixed at run time. `una-hal` reads
`UNA_F_CPU` at build time (default 16 MHz) and exposes it through
`Clock::cpu()`. All baud, SPI, I2C, PWM, delay, and time calculations use that
constant.

## Memory

| Device | Flash | SRAM | EEPROM |
| --- | --- | --- | --- |
| ATmega328P | 32 KiB | 2 KiB | 1 KiB |
| ATmega2560 | 256 KiB | 8 KiB | 4 KiB |

`Pin` stores a 16-bit register base, a bit mask, a pin number, and a mode; a
claimed pin costs five bytes plus one bit in the ownership bitmap. `Instant`
is four bytes, `Timer` is eight bytes, and `Schedule` is eight bytes.
