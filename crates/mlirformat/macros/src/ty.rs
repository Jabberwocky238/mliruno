//! `#[mlir::ty("ns.name", format = "..")]`：方言类型 `!ns.name<..>`，放在结构体上；展开见 [`crate::params`]。

use proc_macro2::TokenStream;

use crate::params::{Kind, expand as params};

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    params(Kind::Type, args, item)
}
