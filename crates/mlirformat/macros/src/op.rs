//! `#[mlir::op]`：待实现（代码生成器）。
use proc_macro2::TokenStream;

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let _ = args;
    Ok(item)
}
