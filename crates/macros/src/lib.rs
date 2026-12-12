//! Procedural macros for uvi.
//!
//! The attributes in this crate are re-exported by `uvi`. They cover the
//! firmware entry point (`#[setup]`, `#[update]` and `#[main]`), hardware
//! interrupts (`#[irq]`), and two attributes that classic AVR cannot support
//! (`#[trap]` and `#[ram]`).
//!
//! Interrupt handlers generate `extern "avr-interrupt"` wrappers. A firmware
//! crate that uses `#[irq]` must therefore opt in to the AVR interrupt ABI:
//!
//! ```ignore
//! #![feature(abi_avr_interrupt)]
//! ```

extern crate proc_macro;

mod entry;
mod irq;
mod unsup;
mod util;
mod vec;

use proc_macro::TokenStream;
use syn::parse_macro_input;

/// Turns a macro result into a token stream, rendering errors as compile
/// errors instead of panicking.
fn expand(result: syn::Result<proc_macro2::TokenStream>) -> TokenStream {
    match result {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// Marks the one-time setup function.
///
/// The function must be a non-`async`, non-`const`, non-`unsafe` `fn` with no
/// arguments, no generics, and no explicit visibility. It may return any type;
/// `#[update]` stores that value as the state passed to every update
/// iteration.
///
/// The function is renamed to `__uvi_setup` and keeps its attributes and body.
/// It must be declared in the same module as the `#[update]` function.
#[proc_macro_attribute]
pub fn setup(args: TokenStream, input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as syn::ItemFn);
    expand(entry::setup(&args.into(), function))
}

/// Marks the repeated update function and emits the firmware entry point.
///
/// Two signatures are supported:
///
/// * `fn update()` — setup runs for its side effects only.
/// * `fn update(state: &mut T)` — the value returned by `#[setup]` is kept in a
///   local and passed to update on every iteration.
///
/// Update functions cannot be `async`, `const`, `unsafe`, generic, or public,
/// and must return `()`.
///
/// The generated wrapper exports `main` in `.init9`:
///
/// ```ignore
/// #[unsafe(export_name = "main")]
/// #[unsafe(link_section = ".init9")]
/// pub extern "C" fn __uvi_main() -> ! {
///     let mut state = __uvi_setup();
///     ::uvi::irq::enable();
///     loop {
///         __uvi_update(&mut state);
///     }
/// }
/// ```
///
/// Interrupts are enabled after setup returns and before the first update
/// call. This ordering is intentional: setup runs with interrupts disabled so
/// that hardware can be configured deterministically.
///
/// `#[cfg(...)]` attributes on the update function are copied to the wrapper,
/// so a conditionally compiled update stays conditionally compiled. The
/// function must be declared in the same module as `#[setup]`.
#[proc_macro_attribute]
pub fn update(args: TokenStream, input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as syn::ItemFn);
    expand(entry::update(&args.into(), function))
}

/// Exports a manually written entry point.
///
/// The function must be `fn() -> !` or `unsafe fn() -> !`, with no arguments,
/// generics, `async`, or explicit visibility. It is renamed to `__uvi_main`
/// and exported as `main` in `.init9`.
///
/// Unlike `#[update]`, this attribute does not enable interrupts and does not
/// call a setup function. Use it when the firmware owns the whole entry loop.
#[proc_macro_attribute]
pub fn main(args: TokenStream, input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as syn::ItemFn);
    expand(entry::main(&args.into(), function))
}

/// Binds a hardware interrupt handler to a vector name.
///
/// The name is resolved against the vector table of the selected MCU, for
/// example `#[irq(TIMER0_COMPA)]`. The handler must be `fn()` or `fn() -> !`
/// (or `unsafe fn`), with no arguments, generics, `async`, or explicit
/// visibility. It keeps its own name and body and is called from a generated
/// wrapper exported as `__vector_N` with the `avr-interrupt` ABI.
///
/// The macro crate must be built with exactly one of the `atmega328p`,
/// `atmega32u4` or `atmega2560` features; `uvi` forwards its MCU feature
/// automatically. An
/// unknown name is a compile error that names both the vector and the selected
/// MCU.
///
/// Firmware using this attribute needs the unstable AVR interrupt ABI:
///
/// ```ignore
/// #![feature(abi_avr_interrupt)]
/// ```
#[proc_macro_attribute]
pub fn irq(args: TokenStream, input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as syn::ItemFn);
    expand(irq::expand(args.into(), &function))
}

/// Reports that CPU traps do not exist on classic AVR.
///
/// This attribute always produces a compile error. Classic AVR has no
/// conventional CPU trap or exception mechanism; bind the specific interrupt
/// vector with `#[irq(NAME)]` instead.
#[proc_macro_attribute]
pub fn trap(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = input;
    unsup::trap(args.into()).into()
}

/// Reports that general SRAM is not executable on classic AVR.
///
/// This attribute always produces a compile error. Classic AVR executes code
/// from flash only, so a function cannot be placed in general SRAM.
#[proc_macro_attribute]
pub fn ram(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = input;
    unsup::ram(args.into()).into()
}
