//! Shared parsing and signature validation helpers.

use proc_macro2::{Span, TokenStream};
use syn::spanned::Spanned;
use syn::{Attribute, FnArg, ItemFn, ReturnType, Type, Visibility};

/// Returns the span of the first token, or the call site for an empty stream.
fn first_span(tokens: &TokenStream) -> Span {
    match tokens.clone().into_iter().next() {
        Some(token) => token.span(),
        None => Span::call_site(),
    }
}

/// Rejects arguments passed to an attribute that takes none.
pub(crate) fn reject_args(args: &TokenStream, attribute: &str) -> syn::Result<()> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(syn::Error::new(
            first_span(args),
            format!("`#[{attribute}]` does not accept arguments"),
        ))
    }
}

/// Rejects signatures that entry-point and interrupt handlers cannot have.
///
/// This covers `async`, `const`, `extern`, variadics, generics and public
/// visibility. When `allow_unsafe` is `false`, `unsafe` is rejected as well.
pub(crate) fn check_common_signature(
    function: &ItemFn,
    attribute: &str,
    allow_unsafe: bool,
) -> syn::Result<()> {
    let signature = &function.sig;

    if !allow_unsafe {
        if let Some(unsafety) = &signature.unsafety {
            return Err(syn::Error::new(
                unsafety.span(),
                format!("`#[{attribute}]` functions cannot be `unsafe`"),
            ));
        }
    }

    if let Some(asyncness) = &signature.asyncness {
        return Err(syn::Error::new(
            asyncness.span(),
            format!("`#[{attribute}]` functions cannot be `async`"),
        ));
    }

    if let Some(constness) = &signature.constness {
        return Err(syn::Error::new(
            constness.span(),
            format!("`#[{attribute}]` functions cannot be `const`"),
        ));
    }

    if let Some(abi) = &signature.abi {
        return Err(syn::Error::new(
            abi.span(),
            format!("`#[{attribute}]` functions must use the Rust ABI"),
        ));
    }

    if signature.variadic.is_some() {
        return Err(syn::Error::new(
            signature.ident.span(),
            format!("`#[{attribute}]` functions cannot be variadic"),
        ));
    }

    if !signature.generics.params.is_empty() || signature.generics.where_clause.is_some() {
        return Err(syn::Error::new(
            signature.generics.span(),
            format!("`#[{attribute}]` functions cannot declare generics"),
        ));
    }

    if !matches!(function.vis, Visibility::Inherited) {
        return Err(syn::Error::new(
            function.vis.span(),
            format!(
                "`#[{attribute}]` functions must not have an explicit visibility; \
                 the macro controls the exported symbol"
            ),
        ));
    }

    Ok(())
}

/// Rejects any parameter on a function that must take none.
pub(crate) fn check_no_inputs(function: &ItemFn, attribute: &str) -> syn::Result<()> {
    match function.sig.inputs.first() {
        Some(argument) => Err(syn::Error::new(
            argument.span(),
            format!("`#[{attribute}]` functions cannot take arguments"),
        )),
        None => Ok(()),
    }
}

/// Returns `true` for the unit type `()`.
pub(crate) fn is_unit(ty: &Type) -> bool {
    match ty {
        Type::Tuple(tuple) => tuple.elems.is_empty(),
        _ => false,
    }
}

/// Returns `true` for the never type `!`.
pub(crate) fn is_never(ty: &Type) -> bool {
    matches!(ty, Type::Never(_))
}

/// Requires the function to return `()` (explicitly or implicitly).
pub(crate) fn check_unit_return(function: &ItemFn, attribute: &str) -> syn::Result<()> {
    match &function.sig.output {
        ReturnType::Default => Ok(()),
        ReturnType::Type(_, ty) if is_unit(ty) => Ok(()),
        ReturnType::Type(_, ty) => Err(syn::Error::new(
            ty.span(),
            format!("`#[{attribute}]` functions must return `()`"),
        )),
    }
}

/// Requires the function to return `!`.
pub(crate) fn check_never_return(function: &ItemFn, attribute: &str) -> syn::Result<()> {
    match &function.sig.output {
        ReturnType::Type(_, ty) if is_never(ty) => Ok(()),
        ReturnType::Type(_, ty) => Err(syn::Error::new(
            ty.span(),
            format!("`#[{attribute}]` functions must return `!`"),
        )),
        ReturnType::Default => Err(syn::Error::new(
            function.sig.ident.span(),
            format!("`#[{attribute}]` functions must return `!`"),
        )),
    }
}

/// The two supported shapes of an `#[update]` function.
pub(crate) enum UpdateKind {
    /// `fn update()`
    NoArgs,
    /// `fn update(state: &mut T)`
    State,
}

/// Validates and classifies the parameter list of an `#[update]` function.
pub(crate) fn update_kind(function: &ItemFn) -> syn::Result<UpdateKind> {
    let mut inputs = function.sig.inputs.iter();

    match (inputs.next(), inputs.next()) {
        (None, _) => Ok(UpdateKind::NoArgs),
        (Some(FnArg::Typed(argument)), None) => match argument.ty.as_ref() {
            Type::Reference(reference) if reference.mutability.is_some() => {
                if reference.lifetime.is_some() {
                    return Err(syn::Error::new(
                        argument.ty.span(),
                        "`#[update]` state must use an elided lifetime, e.g. `&mut State`",
                    ));
                }
                Ok(UpdateKind::State)
            }
            _ => Err(syn::Error::new(
                argument.ty.span(),
                "`#[update]` parameter must be exactly a mutable reference, e.g. `&mut State`",
            )),
        },
        (Some(FnArg::Receiver(receiver)), None) => Err(syn::Error::new(
            receiver.span(),
            "`#[update]` functions cannot take `self`",
        )),
        (Some(_), Some(second)) => Err(syn::Error::new(
            second.span(),
            "`#[update]` functions take at most one `&mut` state argument",
        )),
    }
}

/// Copies the `#[cfg(...)]` attributes of a function.
///
/// The wrapper generated for an update or interrupt handler must be compiled
/// under exactly the same conditions as the user function it calls.
pub(crate) fn cfg_attrs<'a>(attributes: &'a [Attribute]) -> Vec<&'a Attribute> {
    attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"))
        .collect()
}
