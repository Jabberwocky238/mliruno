//! The proc macros of mliruno, all in one crate (user 2026-12-04); each macro in a file of its own,
//! this file only their entries. The code they write names the crate it is for (`::mlircontext`).
//!
//! mlircontext's:
//!
//! * `#[dialect("ns", ops = [A, B<'a>, ..])]` on an empty enum: a dialect, the one place it is
//!   declared; its op enum, one boxed variant per op, with `Dialect`, `DialectSet`, `Contains<T>` for
//!   each op and `Leaf` naming the enum as each op's dialect.
//! * `#[derive(DialectSet)]` on an enum of dialects' op enums: an op set, `DialectSet`, `Embed` and
//!   `Contains` delegated to its variants.

use proc_macro::TokenStream;

mod common;
mod dialect;
mod dialect_set;

#[proc_macro_attribute]
pub fn dialect(attr: TokenStream, item: TokenStream) -> TokenStream {
    dialect::expand(attr.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(DialectSet)]
pub fn derive_dialect_set(item: TokenStream) -> TokenStream {
    dialect_set::expand(item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
