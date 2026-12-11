#!/usr/bin/env bash
# Fetch AVR GCC without root and prepare it for the build scripts.
#
# This script is intentionally explicit: it downloads the Arch Linux packages
# listed by pacman, extracts them under ~/.local/avr-toolchain, and patches the
# collect2 copy so it finds the extracted avr-ld. Adjust the package URLs or
# use your distribution's avr-gcc package if you already have one.
set -euo pipefail

if command -v avr-gcc >/dev/null 2>&1; then
    echo "avr-gcc is already available: $(command -v avr-gcc)"
    exit 0
fi

command -v pacman >/dev/null 2>&1 || {
    echo "Install avr-gcc, avr-binutils, and avr-libc, then rerun this script." >&2
    exit 1
}

prefix="$HOME/.local/avr-toolchain"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$prefix" "$work"
cd "$work"

for package in avr-gcc avr-binutils avr-libc; do
    url="$(pacman -Sp --print-format '%l' "$package" 2>/dev/null | tail -n 1 || true)"
    if [[ -z "$url" ]]; then
        url="$(pacman -Sp "$package" 2>/dev/null | tail -n 1)"
    fi
    echo "Downloading $url"
    curl -sSLO "$url"
done

for archive in ./*.zst; do
    bsdtar -xf "$archive" -C "$prefix"
done

bin="$prefix/usr/bin"
ln -sf avr-ld "$bin/ld"
ln -sf avr-as "$bin/as"
ln -sf avr-ar "$bin/ar"
ln -sf avr-ranlib "$bin/ranlib"
ln -sf avr-objcopy "$bin/objcopy"
ln -sf avr-size "$bin/size"
ln -sf avr-strip "$bin/strip"

# collect2 is configured with an absolute /usr/bin/avr-ld. Point it at the
# extracted toolchain using an equal-length path so the binary can be patched
# without growing.
ln -sfn "$bin" /tmp/avr
collect2="$(find "$prefix/usr/lib/gcc/avr" -name collect2 -type f | head -n 1)"
python3 - "$collect2" <<'PY'
import sys

path = sys.argv[1]
old = b"/usr/bin/avr-ld"
new = b"/tmp/avr/avr-ld"
data = open(path, "rb").read()
if old not in data and new not in data:
    raise SystemExit("collect2 does not reference /usr/bin/avr-ld")
open(path, "wb").write(data.replace(old, new))
PY

echo "Installed AVR toolchain under $prefix"
echo "Add $bin to PATH before building firmware."
