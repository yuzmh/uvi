# Interrupts

## Synopsis

```rust
#![feature(abi_avr_interrupt)]

use una::{irq, setup, update};

#[irq(TIMER1_COMPA)]
fn tick() {
    // handler body
}
```

## Global interrupt control

```rust
use una::irq;

irq::enable();
irq::disable();
let enabled = irq::are_enabled();

let value = irq::free(|| {
    // interrupts are disabled here
    42
});
```

| Function                | Description                                                               |
| ----------------------- | ------------------------------------------------------------------------- |
| `enable()`              | Sets the global interrupt flag (`SEI`).                                   |
| `disable()`             | Clears the global interrupt flag (`CLI`).                                 |
| `are_enabled() -> bool` | Reads the saved `SREG` I bit.                                             |
| `free(body)`            | Runs a closure inside a critical section and restores the previous state. |

`free` saves and restores the complete status register. It nests correctly and
is safe inside an interrupt handler.

## Vector binding

`#[irq(NAME)]` resolves `NAME` against the selected MCU's vector table and emits
a wrapper:

```rust
#[unsafe(export_name = "__vector_N")]
pub extern "avr-interrupt" fn __una_irq_handler() {
    handler();
}
```

The handler keeps its own name and body. It must have no arguments and return
`()` or `!`. Unknown names are compile errors.

Firmware using `#[irq]` must enable the experimental AVR interrupt ABI:

```rust
#![feature(abi_avr_interrupt)]
```

Common names:

| MCU        | Timer0 compare A | UART receive | UART TX complete |
| ---------- | ---------------- | ------------ | ---------------- |
| ATmega328P | `TIMER0_COMPA`   | `USART_RX`   | `USART_TX`       |
| ATmega2560 | `TIMER0_COMPA`   | `USART0_RX`  | `USART0_TX`      |
| ATmega32U4 | `TIMER0_COMPA`   | `USART1_RX`  | `USART1_TX`      |

Vector names come from the avr-libc device headers and the selected PAC. The
full set for the selected MCU is available through `avr-device` and the `irq`
macro.

The `uart` driver owns the USART receive and data-register-empty vectors, and the
`servo` bank owns `TIMER1_COMPA` and `TIMER1_COMPB`. Do not bind those vectors
yourself while the corresponding driver is enabled.

## Interrupt safety

- Keep handlers short.
- Use `irq::free` around shared state that is wider than one byte.
- Do not call blocking bus operations from a handler unless the main loop cannot
  access the same peripheral.
- A counter shared with the main loop should be read inside a critical section.

## Entry points and interrupts

`#[setup]` runs with interrupts disabled. The generated `#[update]` entry enables
global interrupts after setup returns and before the first update call.

`#[main]` is manual: it does not enable interrupts. Call `irq::enable` when the
application is ready.

## Unsupported AVR features

`#[trap]` and `#[ram]` always produce compile errors on classic AVR:

- classic AVR has no conventional CPU trap or exception model;
- general SRAM is not executable.

Use `#[irq]` for peripheral vectors.

## See also

- [Macros](macros.md)
- [Time](time.md)
- [Concepts](concepts.md)
