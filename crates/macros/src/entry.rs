//! Implementation of the `#[setup]`, `#[update]` and `#[main]` attributes.
//!
//! `#[setup]` and `#[update]` work as a pair inside the same module: the
//! update macro emits the `main` entry point that calls both. `#[main]` is the
//! manual alternative for firmware that writes its own entry loop.

use proc_macro2::TokenStream;
use quote::quote;
use syn::ItemFn;

use crate::util::{self, UpdateKind};

/// Renames the setup function to `__una_setup`.
pub(crate) fn setup(args: TokenStream, mut function: ItemFn) -> syn::Result<TokenStream> {
    util::reject_args(&args, "setup")?;
    util::check_common_signature(&function, "setup", false)?;
    util::check_no_inputs(&function, "setup")?;

    function.sig.ident = renamed(&function.sig.ident, "__una_setup");

    Ok(quote! {
        #[doc(hidden)]
        #[allow(dead_code)]
        #function
    })
}

/// Renames the update function and emits the `main` entry wrapper.
pub(crate) fn update(args: TokenStream, mut function: ItemFn) -> syn::Result<TokenStream> {
    util::reject_args(&args, "update")?;
    util::check_common_signature(&function, "update", false)?;
    util::check_unit_return(&function, "update")?;

    let kind = util::update_kind(&function)?;
    let cfgs = util::cfg_attrs(&function.attrs);

    function.sig.ident = renamed(&function.sig.ident, "__una_update");

    let body = match kind {
        UpdateKind::NoArgs => quote! {
            __una_setup();
            ::una::interrupts::enable();
            loop {
                __una_update();
            }
        },
        UpdateKind::State => quote! {
            let mut state = __una_setup();
            ::una::interrupts::enable();
            loop {
                __una_update(&mut state);
            }
        },
    };

    Ok(quote! {
        #function

        #(#cfgs)*
        #[doc(hidden)]
        #[unsafe(export_name = "main")]
        #[unsafe(link_section = ".init9")]
        pub extern "C" fn __una_main() -> ! {
            #body
        }
    })
}

/// Exports a user-written entry point as `main` in `.init9`.
pub(crate) fn main(args: TokenStream, mut function: ItemFn) -> syn::Result<TokenStream> {
    util::reject_args(&args, "main")?;
    util::check_common_signature(&function, "main", true)?;
    util::check_no_inputs(&function, "main")?;
    util::check_never_return(&function, "main")?;

    function.sig.ident = renamed(&function.sig.ident, "__una_main");

    Ok(quote! {
        #[doc(hidden)]
        #[unsafe(export_name = "main")]
        #[unsafe(link_section = ".init9")]
        #function
    })
}

/// Creates a new identifier at the span of the original name.
fn renamed(original: &syn::Ident, name: &str) -> syn::Ident {
    syn::Ident::new(name, original.span())
}
