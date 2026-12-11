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

Each example contains a `.cargo/config.toml` with the target, CPU, linker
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

For the ATmega2560, replace `atmega328p` with `atmega2560`. For the
ATmega32U4, use `atmega32u4`.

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

| Feature | Device |
| --- | --- |
| `atmega328p` | ATmega328P |
| `atmega2560` | ATmega2560 |
| `atmega32u4` | ATmega32U4 |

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

Use `-p m2560` for the ATmega2560 and `-p m32u4` for the ATmega32U4. Select the
correct programmer and port.

## Emulation

The QEMU AVR machines are useful for startup and UART checks:

```sh
qemu-system-avr -M arduino-uno \
  -bios target/avr-none/release/firmware.elf \
  -serial stdio -display none
```

QEMU does not model GPIO readback or Timer0/Timer2 compare interrupts
accurately. Timing-sensitive validation requires hardware.
