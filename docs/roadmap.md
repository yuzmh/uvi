# Multi-architecture roadmap

The framework currently targets AVR. The next porting phases are intentionally
ordered so that each phase validates one new assumption before the next one.

## Phase 1 — finish AVR

| Device | Status |
| --- | --- |
| ATmega328P | supported |
| ATmega2560 | supported |
| ATmega32U4 (Leonardo) | port in progress |
| ATmega4809 (Nano Every) | detailed port plan in `docs/port-4809.md` |

The ATmega32U4 is close enough to the existing AVR drivers to reuse most of the
register layer. The ATmega4809 is AVR8X: it needs new GPIO (`PORTx`), time base
(`TCB0`/`TCA0`), USART, SPI0, TWI0, ADC0, NVMCTRL and clock implementations.

Phase 1 also requires extracting the remaining AVR assumptions from
`una-core`:

- pin maps are already in `una-hal::gpio`;
- timer/PWM models are still AVR-shaped in `una-core`;
- clock frequency is a compile-time AVR constant;
- entry/interrupt macros assume AVR vector names.

## Phase 2 — Cortex-M0+

Recommended order:

1. **STM32G0** — best first Cortex-M target: clean `stm32-rs` PAC, simple clock
   tree, broad availability.
2. **RP2040** — dual-core and PIO; useful for validating timer/PWM abstractions
   and multi-core ownership.
3. **ATSAMD21** — Arduino Zero ecosystem.

A new architecture must provide the same raw HAL modules:

```text
gpio clock delay timer uart spi i2c adc pwm eeprom flash watchdog power irq pac
```

and must decide which modules are genuinely applicable. GPIO should expose a
portable configuration enum; timer/PWM need a small backend abstraction rather
than the AVR timer-number model.

## Phase 3 — higher-complexity targets

- **nRF52840** — Cortex-M4F + BLE; adds radio lifecycle and softdevice/vendor
  integration questions.
- **ESP32-C3/S3** — RISC-V + Wi-Fi/BLE; vendor SDK and radio blobs are a large
  departure from the minimal HAL. Only add after the pure-Rust Cortex-M path is
  stable.

## Non-goals

- No emulation of absent hardware (DAC/RTC/RNG/DMA/CAN/USB) on AVR.
- No claim of hardware validation without a board or a cycle-accurate model.
- No runtime dynamic dispatch in the HAL.
- No architecture support without a real PAC/register source and a reproducible
  build command.
