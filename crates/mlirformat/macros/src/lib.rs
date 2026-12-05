//! Proc macros for mlirformat, exported by it (`mlirformat::mlir::op`); each macro in a file of its
//! own, this file only their entries.
//!
//! * `#[op("ns.name", ..)]` on a struct: an op, its syntax, traits, effects and checks.
//! * `#[dialect("ns", ops = [..])]` on an empty enum: a dialect, the one place it is declared.
//! * `#[registry]` on an enum of dialects: a registry, the ops a program knows.
//! * `#[derive(Cases)]`, `syntax! { .. }`: a dialect enum attribute's cases, a hand-written syntax.
//! * `mlir_cases! { .. }`: the unit tests of an op or a dialect, their expectations `mlir-opt`'s.

use proc_macro::TokenStream;
use syn::{parse_macro_input, Error, ItemEnum, ItemStruct};

mod cases;
mod dialect;
mod interface_list;
mod layout;
mod mlir_cases;
mod op;
mod registry;
mod syntax;

#[proc_macro_attribute]
pub fn op(args: TokenStream, item: TokenStream) -> TokenStream {
    if let Err(e) = layout::check(&args, "#[op]") {
        return e.into_compile_error().into();
    }
    let args = parse_macro_input!(args as op::OpArgs);
    let item = parse_macro_input!(item as ItemStruct);
    args.expand(item).unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn dialect(args: TokenStream, item: TokenStream) -> TokenStream {
    if let Err(e) = layout::check(&args, "#[dialect]") {
        return e.into_compile_error().into();
    }
    let args = parse_macro_input!(args as dialect::Args);
    let item = parse_macro_input!(item as ItemEnum);
    dialect::expand(args, item).unwrap_or_else(Error::into_compile_error).into()
}

#[proc_macro_attribute]
pub fn registry(args: TokenStream, item: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new(proc_macro2::Span::call_site(), "`#[registry]` takes no argument").into_compile_error().into();
    }
    let item = parse_macro_input!(item as ItemEnum);
    registry::expand(item).unwrap_or_else(Error::into_compile_error).into()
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
