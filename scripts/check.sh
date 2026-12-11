#!/usr/bin/env bash
# Run all host, AVR, and firmware checks available in this environment.
set -eu

source "$(dirname "$0")/env.sh"

mcu_build() {
    local mcu="$1"
    local cpu="$2"
    shift 2
    local features="$1"
    shift

    echo "== AVR $mcu: $features =="
    RUSTFLAGS="-C target-cpu=$cpu" \
        cargo +nightly build -p una --target avr-none --release \
        --no-default-features -F "$mcu,$features" -Zbuild-std=core "$@"
}

echo "== formatting =="
cargo +nightly fmt --all -- --check

echo "== host tests =="
cargo +nightly test -p una-core

echo "== host clippy =="
cargo +nightly clippy -p una-core --all-targets -- -D warnings

echo "== AVR library builds =="
mcu_build atmega328p atmega328p "gpio,delay"
mcu_build atmega328p atmega328p "gpio,delay,timer"
mcu_build atmega328p atmega328p "gpio,delay,timer,uart,spi,i2c,adc,pwm,eeprom,watchdog,power"
mcu_build atmega2560 atmega2560 "gpio,delay"
mcu_build atmega2560 atmega2560 "gpio,delay,timer"
mcu_build atmega2560 atmega2560 "gpio,delay,timer,uart,spi,i2c,adc,pwm,eeprom,watchdog,power"

echo "== examples =="
for example in uno-blink mega-blink uno-serial; do
    echo "-- $example"
    (cd "examples/$example" && cargo +nightly build --release)
done

echo "== firmware sizes =="
for elf in \
    examples/uno-blink/target/avr-none/release/uno-blink.elf \
    examples/mega-blink/target/avr-none/release/mega-blink.elf \
    examples/uno-serial/target/avr-none/release/uno-serial.elf
do
    if [[ -f "$elf" ]]; then
        avr-size "$elf"
    fi
done

echo "== QEMU smoke test =="
output="$(
    timeout 3 \
        qemu-system-avr -M arduino-uno \
        -bios examples/uno-serial/target/avr-none/release/uno-serial.elf \
        -serial stdio -display none 2>/dev/null || true
)"
printf '%s' "$output" | head -c 120
printf '\n'

case "$output" in
    *una*) echo "QEMU: firmware reached the update loop" ;;
    *) echo "QEMU: expected UART output was not observed" >&2; exit 1 ;;
esac

echo "== all checks passed =="
