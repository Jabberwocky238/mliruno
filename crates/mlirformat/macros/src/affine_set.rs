//! `affine_set!("(d0)[s0] : (d0 - s0 >= 0)")`：编译期解析 integer set，生成构造 `mlircontext::IntegerSet` 的代码。
//! 写错的 set 直接编译不过；运行时不再解析。

use mlircontext::IntegerSet;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use crate::affine_expr::tokens;

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let lit: LitStr = syn::parse2(input)?;
    let s = IntegerSet::parse(&lit.value()).ok_or_else(|| Error::new(lit.span(), format!("不是合法的 affine set：`{}`", lit.value())))?;
    let (dims, syms) = (s.dims, s.syms);
    let constraints = s.constraints.iter().map(|(e, eq)| {
        let e = tokens(e);
        quote!((#e, #eq))
    });
    Ok(quote!(::mlircontext::IntegerSet { dims: #dims, syms: #syms, constraints: ::std::vec![#(#constraints),*] }))
}
