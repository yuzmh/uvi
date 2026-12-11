# Installation

## Requirements

- A pinned nightly Rust toolchain with `rust-src`; the repository includes
  `rust-toolchain.toml`.
- AVR GCC, AVR binutils, and avr-libc for linking.
- The `avr-none` target, built from source with `build-std = ["core"]`.

The exact package names depend on the host distribution. On Arch Linux:

```sh
sudo pacman -S avr-gcc avr-binutils avr-libc
```

## Toolchain

```toml
# rust-toolchain.toml
[toolchain]
channel = "nightly-2026-12-06"
components = ["rust-src"]
profile = "minimal"
```

The pinned nightly is required for AVR inline assembly and the experimental AVR
interrupt ABI.

## Build configuration

A firmware crate contains a `.cargo/config.toml` with the target, CPU, linker
script, and standard-library build settings:

```toml
[build]
target = "avr-none"
rustflags = [
    "-C",
    "target-cpu=atmega328p",
    "-C",
    "link-arg=-mmcu=atmega328p",
]

[unstable]
build-std = ["core"]

[target.avr-none]
linker = "avr-gcc"
```

For the ATmega2560, replace `atmega328p` with `atmega2560`. The `-C target-cpu`
value must match the selected MCU feature; a mismatch stops the build.

## Clock frequency

The AVR clock is selected by fuses and fixed at run time. `una-hal` reads the
`UNA_F_CPU` environment variable at build time; the default is 16 MHz.

```sh
UNA_F_CPU=8000000 cargo build --release
```

The value is used for delays, baud rates, SPI/I2C frequencies, and timer
configuration. It must match the actual fused clock.

## Create a firmware crate

```sh
cargo new --bin firmware
```

Add `una` and select one MCU feature:

```toml
[dependencies]
una = { version = "0.1", features = ["atmega328p"] }
```

| Feature       | Device                 | `-C target-cpu`              | `avr-device` PAC |
| ------------- | ---------------------- | ---------------------------- | ---------------- |
| `atmega328p`  | ATmega328P             | `atmega328p`                 | `atmega328p`     |
| `atmega328pb` | ATmega328PB            | `atmega328pb`                | `atmega328pb`    |
| `atmega2560`  | ATmega2560             | `atmega2560`                 | `atmega2560`     |
| `atmega32u4`  | ATmega32U4             | `atmega32u4`                 | `atmega32u4`     |
| `atmega16u4`  | ATmega16U4             | `atmega16u4`                 | `atmega32u4`     |
| `atmega32u2`  | ATmega32U2, ATmega16U2 | `atmega32u2` or `atmega16u2` | `atmega32u2`     |
| `atmega1284p` | ATmega1284P            | `atmega1284p`                | `atmega1284p`    |
| `attiny85`    | ATtiny85               | `attiny85`                   | `attiny85`       |
| `attiny84`    | ATtiny84               | `attiny84`                   | `attiny84`       |
| `attiny88`    | ATtiny88               | `attiny88`                   | `attiny88`       |

The ATmega16U4 has the same register map as the ATmega32U4, so `atmega16u4`
builds use `avr-device`'s ATmega32U4 PAC.

The `atmega32u2` feature covers both the ATmega32U2 and the ATmega16U2. Select
the matching target CPU so the linker and avr-libc headers use the right part.

The default feature set includes `uart`, `spi`, `i2c`, and `adc`. These
peripherals are not present on every MCU, and enabling an unavailable feature is
a compile error. For an ATtiny or ATmega16U2/32U2 build, disable default
features and enable only the features the part provides:

```toml
[dependencies]
una = {
    version = "0.1",
    default-features = false,
    features = [
        "attiny84",
        "gpio",
        "delay",
        "clock",
        "timer",
        "pwm",
        "eeprom",
        "flash",
        "watchdog",
        "power",
    ],
}
```

See [Features and support](features.md) for the per-device availability table.

Create `.cargo/config.toml` as shown above, then build:

```sh
cargo build --release
```

The resulting ELF is `target/avr-none/release/firmware.elf`.

## Flash

With `avrdude`:

```sh
avrdude -c arduino -p m328p -P /dev/ttyACM0 -U flash:w:firmware.elf:e
```

Use `-p m328pb` for the ATmega328PB where avrdude supports it, `-p m2560` for
the ATmega2560, `-p m32u4` for the ATmega32U4 or ATmega16U4, `-p m32u2` or
`-p m16u2` for the USB U2 parts, and `-p m1284p` for the ATmega1284P. The
ATtiny parts use `-p t85`, `-p t84`, and `-p t88`. Select the correct programmer
and port.

## Emulation

The QEMU AVR machines are useful for startup and UART checks. The `arduino-uno`
and `arduino-mega` machines cover the ATmega328P and ATmega2560; the other parts
require hardware.

```sh
qemu-system-avr -M arduino-uno \
  -bios target/avr-none/release/firmware.elf \
  -serial stdio -display none
```

QEMU does not model GPIO readback or Timer0/Timer2 compare interrupts
accurately. Timing-sensitive validation requires hardware.
