#!/usr/bin/env bash
# Run host, AVR, and firmware checks available in this environment.
set -eu

source "$(dirname "$0")/env.sh"

mcu_build() {
    local mcu="$1"
    local cpu="$2"
    local features="$3"

    echo "== AVR $mcu: $features =="
    RUSTFLAGS="-C target-cpu=$cpu" \
        cargo build -p una --target avr-none --release \
        --no-default-features -F "$mcu,$features" -Zbuild-std=core
}

echo "== formatting =="
cargo fmt --all -- --check

echo "== host tests =="
cargo test -p una-core

echo "== host clippy =="
cargo clippy --workspace --all-targets --all-features -- \
    -D warnings -W clippy::pedantic -W clippy::nursery

echo "== AVR library builds =="
mcu_build atmega328p atmega328p "gpio,delay,clock"
mcu_build atmega328p atmega328p "gpio,delay,clock,timer"
mcu_build atmega328p atmega328p "gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,flash,watchdog,power"
mcu_build atmega2560 atmega2560 "gpio,delay,clock"
mcu_build atmega2560 atmega2560 "gpio,delay,clock,timer"
mcu_build atmega2560 atmega2560 "gpio,delay,clock,timer,uart,spi,i2c,adc,pwm,eeprom,flash,watchdog,power"

echo "== examples =="
for example in uno-gpio uno-manual uno-blink mega-blink uno-serial mega-serial uno-irq uno-selftest; do
    echo "-- $example"
    (cd "examples/$example" && cargo build --release)
done

echo "== firmware sizes =="
for elf in \
    examples/uno-gpio/target/avr-none/release/uno-gpio.elf \
    examples/uno-blink/target/avr-none/release/uno-blink.elf \
    examples/mega-blink/target/avr-none/release/mega-blink.elf \
    examples/uno-serial/target/avr-none/release/uno-serial.elf \
    examples/uno-selftest/target/avr-none/release/uno-selftest.elf
do
    if [[ -f "$elf" ]]; then
        avr-size "$elf"
    fi
done

qemu_check() {
    local machine="$1"
    local elf="$2"
    local expected="$3"
    local output

    output="$(
        timeout 3 qemu-system-avr -M "$machine" -bios "$elf" \
            -serial stdio -display none 2>/dev/null || true
    )"
    printf '%s' "$output" | head -c 160
    printf '\n'

    case "$output" in
        *"$expected"*) echo "QEMU $machine: observed '$expected'" ;;
        *) echo "QEMU $machine: expected '$expected' was not observed" >&2; exit 1 ;;
    esac
}

echo "== QEMU smoke tests =="
qemu_check arduino-uno \
    examples/uno-serial/target/avr-none/release/uno-serial.elf "una"
qemu_check arduino-mega-2560-v3 \
    examples/mega-serial/target/avr-none/release/mega-serial.elf "una mega"
qemu_check arduino-uno \
    examples/uno-irq/target/avr-none/release/uno-irq.elf "irq ready"
qemu_check arduino-uno \
    examples/uno-selftest/target/avr-none/release/uno-selftest.elf "SELFTEST OK"

echo "== all checks passed =="
