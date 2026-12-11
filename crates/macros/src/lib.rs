//! Procedural macros for una.

extern crate proc_macro;

use proc_macro::TokenStream;

/// Marks the one-time setup function.
#[proc_macro_attribute]
pub fn setup(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// Marks the repeated update function.
#[proc_macro_attribute]
pub fn update(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// Marks a manual entry point.
#[proc_macro_attribute]
pub fn main(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// Binds a hardware interrupt handler.
#[proc_macro_attribute]
pub fn irq(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// Binds a CPU trap handler.
#[proc_macro_attribute]
pub fn trap(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// Places a function in RAM.
#[proc_macro_attribute]
pub fn ram(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}
