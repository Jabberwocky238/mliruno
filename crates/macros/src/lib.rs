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
//!
//! mlirformat's (the code they write names `::mlirformat`):
//!
//! * `#[op("ns.name", ..)]` on a struct: an op, its syntax, traits, effects and checks.
//! * `#[derive(Cases)]`, `syntax! { .. }`: a dialect enum attribute's cases, a hand-written syntax.
//! * `mlir_cases! { .. }`: the unit tests of an op or a dialect, their expectations `mlir-opt`'s.

use proc_macro::TokenStream;
use syn::{parse_macro_input, Error, ItemEnum, ItemStruct};

mod cases;
mod common;
mod dialect;
mod dialect_set;
mod mlir_cases;
mod op;
mod syntax;

#[proc_macro_attribute]
pub fn dialect(attr: TokenStream, item: TokenStream) -> TokenStream {
    dialect::expand(attr.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(DialectSet)]
pub fn derive_dialect_set(item: TokenStream) -> TokenStream {
    dialect_set::expand(item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn op(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as op::OpArgs);
    let item = parse_macro_input!(item as ItemStruct);
    args.expand(item).unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro_derive(Cases)]
pub fn cases(item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as ItemEnum);
    cases::expand(&item).unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro]
pub fn syntax(input: TokenStream) -> TokenStream {
    let rules = parse_macro_input!(input as syntax::Rules);
    rules.expand().unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro]
pub fn mlir_cases(input: TokenStream) -> TokenStream {
    let cases = parse_macro_input!(input as mlir_cases::Cases);
    cases.expand().unwrap_or_else(Error::into_compile_error).into()
}
