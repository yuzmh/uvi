# Flash

## Synopsis

```rust
use una::Flash;

let flash = Flash::new();
let byte = flash.read(0)?;
```

Writing requires the boot-loader section and is unsafe:

```rust
use una::Flash;

let mut flash = Flash::new();
let page = [0xFF; 128];

unsafe {
    flash.erase_page(0)?;
    flash.write_page(0, &page)?;
}
```

## Description

`Flash` reads program memory with `LPM`/`ELPM` and writes it with `SPM`. Reads
are safe and range-checked. Erase and write are unsafe because classic AVR only
permits `SPM` while executing from the boot-loader section.

## Methods

| Method | Description |
| --- | --- |
| `Flash::new()` | Creates an accessor. |
| `len() -> u32` | Total flash bytes. |
| `is_empty() -> bool` | Always false. |
| `page_size() -> u16` | Page size in bytes. |
| `read(address) -> Result<u8>` | Reads one byte. |
| `unsafe erase_page(address) -> Result<()>` | Erases one page. |
| `unsafe write_page(address, data) -> Result<()>` | Writes one full page. |
| `unsafe erase(address) -> Result<()>` | Alias for `erase_page`. |
| `unsafe write(address, data) -> Result<()>` | Alias for `write_page`. |

## Device sizes

| Device | Flash | Page |
| --- | --- | --- |
| ATmega328P | 32768 B | 128 B |
| ATmega2560 | 262144 B | 256 B |
| ATmega32U4 | 32768 B | 128 B |

Addresses at or above `len` return `Error::OutOfRange`. Unaligned page
addresses, a slice that is not exactly one page, and out-of-range pages return
`Error::InvalidArgument` or `Error::OutOfRange`.

## Safety contract

`erase_page` and `write_page` are unsafe. The caller must guarantee:

- execution from the boot-loader section;
- no code executes from the target page during the operation;
- the target page is not used for interrupt vectors or the running code;
- the device lock bits and boot section allow self-programming;
- exclusive access to the flash controller.

Violating these requirements can corrupt the application or lock the device.

## Reading program memory

`read` returns the byte at a byte address, not a word address. It uses `LPM` on
devices with 16-bit program counters and `ELPM` with `RAMPZ` on the ATmega2560.

## Example

```rust
use una::Flash;

fn read_signature() -> una::Result<u8> {
    let flash = Flash::new();
    flash.read(0)
}
```

## Notes

- There is no chip-erase API.
- The write/erase path blocks until `SPMEN` clears, with a bounded timeout.
- Boot-loader execution is not detectable at run time; the safety contract is
  the caller's responsibility.
- QEMU can exercise reads; writes depend on the emulated flash controller.

## See also

- [EEPROM](eeprom.md)
- [Errors](errors.md)
- [Concepts](concepts.md)
