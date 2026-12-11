# Memory

## EEPROM

```rust
use una::Eeprom;

let mut eeprom = Eeprom::new();
eeprom.write(0, 0x42)?;
let value = eeprom.read(0)?;
eeprom.update(0, 0x43)?;
```

The EEPROM keeps its contents across reset and power loss. Writes erase and
program one byte in a single internal cycle, taking about 3.4 ms. The driver
blocks until the controller is ready.

Methods: `new`, `len`, `is_empty`, `read`, `write`, `update`.

`update` reads first and skips the write when the value is unchanged. This
reduces wear. Each byte is rated for about 100,000 erase/write cycles.

Capacities:

| Device | Bytes |
| --- | --- |
| ATmega328P | 1024 |
| ATmega2560 | 4096 |

## Flash

```rust
use una::Flash;

let flash = Flash::new();
let first = flash.read(0)?;
```

Flash reads use `LPM`/`ELPM` and are safe. Page erase and write use `SPM` and
are unsafe because classic AVR permits `SPM` only while executing from the
boot-loader section.

```rust
let mut flash = Flash::new();
let page = [0xFF; 128];

unsafe {
    flash.erase_page(0)?;
    flash.write_page(0, &page)?;
}
```

Page sizes:

| Device | Flash | Page |
| --- | --- | --- |
| ATmega328P | 32768 B | 128 B |
| ATmega2560 | 262144 B | 256 B |

The caller must guarantee boot-section execution, page alignment, an exact
page-sized slice, and that no code executes from the target page during the
operation.
