//! `affine_set!("(d0)[s0] : (d0 - s0 >= 0)")`：编译期解析 affine set，生成构造 `mlircontext::AffineSet` 的代码。
//! 写错的 set 直接编译不过；运行时不再解析。

use mlircontext::AffineSet;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use crate::affine_expr::tokens;

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    let lit: LitStr = syn::parse2(input)?;
    let s = AffineSet::parse(&lit.value()).ok_or_else(|| Error::new(lit.span(), format!("不是合法的 affine set：`{}`", lit.value())))?;
    let (dims, syms) = (s.dims, s.syms);
    let constraints = s.constraints.iter().map(|(e, eq)| {
        let e = tokens(root, e);
        quote!((#e, #eq))
    });
    Ok(quote!(#root::AffineSet { dims: #dims, syms: #syms, constraints: ::std::vec![#(#constraints),*] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> syn::Result<String> {
        expand(quote!(#s)).map(|t| t.to_string().replace(' ', ""))
    }

    #[test]
    fn constraints() {
        let c = code("(d0)[s0] : (d0 - s0 >= 0, d0 == 0)").unwrap();
        assert!(c.contains("dims:1u32") && c.contains("syms:1u32"), "{c}");
        // 一个不等式、一个等式
        assert!(c.contains(",false)") && c.contains(",true)"), "{c}");
    }

    #[test]
    fn rejects_bad_sets() {
        for bad in ["", "(d0) : (d0 > 0)", "(d0) : (d1 >= 0)", "(d0) (d0 >= 0)", "(d0) : (d0 >= 0"] {
            assert!(code(bad).is_err(), "`{bad}` 应当报错");
        }
        assert!(expand(quote!(x)).is_err(), "参数要是字符串");
    }
}
