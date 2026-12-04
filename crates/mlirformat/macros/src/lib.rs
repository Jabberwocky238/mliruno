//! Proc macros for mlirformat, exported by it (`mlirformat::mlir::op`); each macro in a file of its
//! own, this file only their entries.
//!
//! * `#[op("ns.name", ..)]` on a struct: an op, its syntax, traits, effects and checks.
//! * `#[derive(Ops)]` on a dialect's enum or a set of dialects: reading, printing and checks by `match`.
//! * `#[derive(Cases)]`, `syntax! { .. }`: a dialect enum attribute's cases, a hand-written syntax.
//! * `mlir_cases! { .. }`: the unit tests of an op or a dialect, their expectations `mlir-opt`'s.

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput, Error, ItemEnum, ItemStruct};

mod cases;
mod mlir_cases;
mod op;
mod ops;
mod syntax;

#[proc_macro_attribute]
pub fn op(args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as op::OpArgs);
    let item = parse_macro_input!(item as ItemStruct);
    args.expand(item).unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro_derive(Ops, attributes(ops))]
pub fn ops(item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as DeriveInput);
    ops::expand(&item).unwrap_or_else(Error::into_compile_error).into()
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

/// The unit tests of an op or a dialect (`accept` / `reject_parse` / `reject_verify` cases),
/// their expectations `mlir-opt`'s
#[proc_macro]
pub fn mlir_cases(input: TokenStream) -> TokenStream {
    let cases = parse_macro_input!(input as mlir_cases::Cases);
    cases.expand().unwrap_or_else(Error::into_compile_error).into()
}
