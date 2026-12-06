//! `#[mlir::dialect]`：待实现。
use proc_macro2::TokenStream;

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let _ = args;
    Ok(item)
}
