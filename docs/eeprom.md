# EEPROM

## Synopsis

```rust
use uvi::Eeprom;

let mut eeprom = Eeprom::new();
eeprom.write(0, 0x42)?;
let value = eeprom.read(0)?;
eeprom.update(0, 0x43)?;
```

## Description

`Eeprom` provides blocking byte access to the on-chip EEPROM. Data survives
reset and power loss. A write erases and programs one byte in a single internal
cycle, so no separate erase step is required.

## Methods

| Method                                 | Description                              |
| -------------------------------------- | ---------------------------------------- |
| `Eeprom::new()`                        | Creates an accessor; no hardware access. |
| `len() -> u16`                         | Number of addressable bytes.             |
| `is_empty() -> bool`                   | Always false.                            |
| `read(address) -> Result<u8>`          | Reads one byte.                          |
| `write(address, value) -> Result<()>`  | Erases and writes one byte.              |
| `update(address, value) -> Result<()>` | Writes only if the value differs.        |

## Capacities

| Device      | Bytes |
| ----------- | ----- |
| ATmega328P  | 1024  |
| ATmega328PB | 1024  |
| ATmega2560  | 4096  |
| ATmega32U4  | 1024  |
| ATmega16U4  | 1024  |
| ATmega32U2  | 1024  |
| ATmega1284P | 4096  |
| ATtiny85    | 512   |
| ATtiny84    | 512   |
| ATtiny88    | 512   |

Addresses at or above the capacity return `Error::OutOfRange`.

## Timing

A write blocks for about 3.4 ms while the controller performs the erase and
program cycle. The driver waits with a bounded poll and returns `Error::Timeout`
if the controller never becomes ready.

`update` reads first and skips the write when the stored value already matches.
This is the preferred method for configuration values that change rarely.

## Endurance

Each byte is rated for approximately 100,000 erase/write cycles. Avoid writing
in tight loops. Use `update` to avoid unnecessary wear.

## Interrupt safety

The EEMPE/EEPE write sequence is performed inside a critical section so the two
control writes remain within the required four-cycle window.

## Example

```rust
use uvi::Eeprom;

fn persist_counter(value: u8) -> uvi::Result<u8> {
    let mut eeprom = Eeprom::new();
    eeprom.update(0, value)?;
    eeprom.read(0)
}
```

## See also

- [Flash](flash.md)
- [Errors](errors.md)
- [System](clock.md)
