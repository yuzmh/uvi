# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.1.0] - Unreleased

### Added

- `uvi` facade, `uvi-core`, `uvi-hal`, `uvi-macros`, and `uvi-build` crates.
- Support for the ATmega328P/328PB, ATmega2560, ATmega32U4/16U4,
  ATmega32U2/16U2, ATmega1284P, and ATtiny85/84/88.
- GPIO with move-only pins, compile-time `pin!`/`pins!` helpers, and an optional
  `pin-ownership` runtime registry.
- UART, SPI, I2C, ADC, PWM, EEPROM, flash, watchdog, power, clock, and timer
  drivers.
- PID, filters, ramping, buttons, encoders, steppers, tone, and servo helpers.
- MkDocs user manual, host tests, AVR Clippy matrix, and example firmware.

### Known limitations

- No physical hardware validation yet.
- QEMU does not model GPIO readback or Timer0/Timer2 interrupts reliably.
- Flash writes require execution from the boot-loader section.
