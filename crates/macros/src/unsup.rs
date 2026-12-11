//! Attributes that classic AVR cannot support.
//!
//! Both attributes accept arguments so that the user gets the explanatory
//! error instead of a syntax error from the macro machinery.

use proc_macro2::{Span, TokenStream};

/// The `#[trap]` attribute is not implementable on classic AVR.
pub(crate) fn trap(_args: TokenStream) -> TokenStream {
    syn::Error::new(
        Span::call_site(),
        "`#[trap]` is not supported on classic AVR: the CPU has no trap or \
         exception mechanism. Handle the specific interrupt vector with \
         `#[irq(NAME)]` or write the condition check in your entry point.",
    )
    .to_compile_error()
}

/// The `#[ram]` attribute is not implementable on classic AVR.
pub(crate) fn ram(_args: TokenStream) -> TokenStream {
    syn::Error::new(
        Span::call_site(),
        "`#[ram]` is not supported on classic AVR: general SRAM is not \
         executable. Classic AVR executes code from flash program memory \
         only.",
    )
    .to_compile_error()
}
