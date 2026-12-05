//! mlirpass's proc macros, reached through `mlirpass` (never `mlirpass_macros::` directly).
//!
//! The old ones (`#[pass]`, `#[patterns]`, `#[ops]`, `blocks!`) wrote code for `Body` and
//! `Box<dyn Op>` and are gone with the port onto SSA<O>. Passes and patterns are types composed
//! statically (no function pointers, no dynamic dispatch); a macro is here only where that needs
//! one, one macro per file.

mod interface_list;
mod interfaces;

/// A dialect's mlirpass interfaces: `interfaces!(path::to::XDialect { I(OpA, OpB), .. })` writes
/// the dialect enum's `IOps` for every interface mlirpass dispatches (see `interfaces.rs`)
#[proc_macro]
pub fn interfaces(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    interfaces::expand(input.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
