//! `affine_map!("(d0, d1)[s0] -> (d0 + s0, d1)")`：编译期解析 affine map，生成构造 `mlircontext::AffineMap` 的代码。
//! 写错的 map 直接编译不过；运行时不再解析。

use mlircontext::AffineMap;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, LitStr};

use crate::affine_expr::tokens;

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    let lit: LitStr = syn::parse2(input)?;
    let m = AffineMap::parse(&lit.value()).ok_or_else(|| Error::new(lit.span(), format!("不是合法的 affine map：`{}`", lit.value())))?;
    let (dims, syms) = (m.dims, m.syms);
    let results = m.results.iter().map(|e| tokens(root, e));
    Ok(quote!(#root::AffineMap { dims: #dims, syms: #syms, results: ::std::vec![#(#results),*] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> syn::Result<String> {
        expand(quote!(#s)).map(|t| t.to_string().replace(' ', ""))
    }

    #[test]
    fn dims_syms_results() {
        let c = code("(d0, d1)[s0] -> (d0 + s0, d1)").unwrap();
        assert!(c.contains("dims:2u32") && c.contains("syms:1u32"), "{c}");
        assert!(c.contains("AffineBin::Add") && c.contains("Dim(0u32)") && c.contains("Sym(0u32)") && c.contains("Dim(1u32)"), "{c}");
        // 无维度、空结果
        let c = code("() -> ()").unwrap();
        assert!(c.contains("dims:0u32") && c.contains("results:::std::vec![]"), "{c}");
        // 常量、乘、floordiv / ceildiv / mod
        let c = code("(d0) -> (d0 * 4 + 2, d0 floordiv 2, d0 ceildiv 3, d0 mod 5)").unwrap();
        for k in ["Mul", "FloorDiv", "CeilDiv", "Mod", "Const(2i64)"] {
            assert!(c.contains(k), "{k}: {c}");
        }
    }

    #[test]
    fn rejects_bad_maps() {
        for bad in ["", "(d0) -> (d1)", "(d0 -> (d0)", "(d0) (d0)", "(d0)[s0] -> (s1)", "(d0) -> (d0 * d0)"] {
            assert!(code(bad).is_err(), "`{bad}` 应当报错");
        }
        assert!(expand(quote!(42)).is_err(), "参数要是字符串");
    }
}
