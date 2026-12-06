//! `affine_map!("(d0, d1)[s0] -> (d0 + s0, d1)")`：编译期解析 affine map，生成构造 `mlircontext::AffineMap` 的代码。
//! 写错的 map 直接编译不过；运行时不再解析。

use mlircontext::AffineMap;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use crate::affine_expr::tokens;

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let lit: LitStr = syn::parse2(input)?;
    let m = AffineMap::parse(&lit.value()).ok_or_else(|| Error::new(lit.span(), format!("不是合法的 affine map：`{}`", lit.value())))?;
    let (dims, syms) = (m.dims, m.syms);
    let results = m.results.iter().map(tokens);
    Ok(quote!(::mlircontext::AffineMap { dims: #dims, syms: #syms, results: ::std::vec![#(#results),*] }))
}
