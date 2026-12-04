//! Proc macros for mlircontext.
//!
//! * `#[ops(A, B<'a>, ..)]` on an empty enum: a dialect's op enum, one boxed variant per op, with
//!   `OpSet`, `Contains<T>` for each op and `Leaf` naming the enum as each op's dialect.
//! * `#[derive(OpSet)]` on an enum of dialects' op enums: an op set, `OpSet`, `Embed` and
//!   `Contains` delegated to its variants.

use proc_macro::TokenStream;

mod common;
mod op_set;
mod ops;

#[proc_macro_attribute]
pub fn ops(attr: TokenStream, item: TokenStream) -> TokenStream {
    ops::expand(attr.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[proc_macro_derive(OpSet)]
pub fn derive_op_set(item: TokenStream) -> TokenStream {
    op_set::expand(item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}
