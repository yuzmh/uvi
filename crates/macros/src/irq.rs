//! Implementation of the `#[irq(NAME)]` attribute.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::spanned::Spanned;
use syn::{ItemFn, LitStr, ReturnType};

use crate::util;
use crate::vectors;

/// Resolves the vector name and emits the `avr-interrupt` wrapper.
pub(crate) fn expand(args: TokenStream, function: ItemFn) -> syn::Result<TokenStream> {
    let name = parse_name(args, function.sig.ident.span())?;

    util::check_common_signature(&function, "irq", true)?;
    util::check_no_inputs(&function, "irq")?;
    check_return(&function)?;

    let mcu = vectors::selected_mcu()
        .map_err(|message| syn::Error::new(function.sig.ident.span(), message))?;

    let vector = vectors::lookup(mcu, &name.to_string()).ok_or_else(|| {
        syn::Error::new(
            name.span(),
            format!(
                "unknown interrupt vector `{name}` for the selected MCU `{}`",
                mcu.name()
            ),
        )
    })?;

    let cfgs = util::cfg_attrs(&function.attrs);
    let handler = function.sig.ident.clone();
    let wrapper = syn::Ident::new(&format!("__una_irq_{name}"), name.span());
    let export_name = LitStr::new(&format!("__vector_{vector}"), name.span());

    let call = if function.sig.unsafety.is_some() {
        quote!(unsafe { #handler() })
    } else {
        quote!(#handler())
    };

    Ok(quote! {
        #function

        #(#cfgs)*
        #[doc(hidden)]
        #[allow(non_snake_case)]
        #[unsafe(export_name = #export_name)]
        pub extern "avr-interrupt" fn #wrapper() {
            #call;
        }
    })
}

/// Parses the single vector name argument.
fn parse_name(args: TokenStream, span: Span) -> syn::Result<syn::Ident> {
    if args.is_empty() {
        return Err(syn::Error::new(
            span,
            "`#[irq(NAME)]` requires exactly one vector name, \
             for example `#[irq(TIMER0_COMPA)]`",
        ));
    }

    syn::parse2::<syn::Ident>(args)
}

/// Requires the handler to return either `()` or `!`.
fn check_return(function: &ItemFn) -> syn::Result<()> {
    match &function.sig.output {
        ReturnType::Default => Ok(()),
        ReturnType::Type(_, ty) if util::is_unit(ty) || util::is_never(ty) => Ok(()),
        ReturnType::Type(_, ty) => Err(syn::Error::new(
            ty.span(),
            "`#[irq]` handlers must return `()` or `!`",
        )),
    }
}
