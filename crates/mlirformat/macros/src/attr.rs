//! `#[mlir::attr("ns.name", format = "..")]`：方言属性 `#ns.name<..>` / `#ns<name ..>`，放在结构体或枚举上；展开见
//! [`crate::params`]。

use proc_macro2::TokenStream;

use crate::params::{Kind, expand as params};

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    params(Kind::Attr, args, item)
}
