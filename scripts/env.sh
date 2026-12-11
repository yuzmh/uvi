#!/usr/bin/env bash
# Shared environment for local una validation.
set -eu

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ -x "$HOME/.local/avr-toolchain/usr/bin/avr-gcc" ]]; then
    export PATH="$HOME/.local/avr-toolchain/usr/bin:$PATH"
fi

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"

cd "$root"
