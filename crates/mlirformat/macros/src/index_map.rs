//! `linalg_named` 的 `maps` / `memo`：`(d0, d1)[s0] -> (d0 * s0 + d1, d1)` 写成构造 `AffineMap` 的代码。
//!
//! 只收命名 op 用到的写法：维度依次叫 `d0..`、符号依次叫 `s0..`，结果由它们、整数、`+`、`*`、括号组成。
//! 正好都是 Rust 表达式的写法，交给 `syn` 解析；别的写法编译不过。

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{BinOp, Error, Expr, ExprLit, Ident, Lit, LitStr, Token, bracketed, parenthesized};

/// 一个索引映射
pub struct IndexMap {
    pub dims: u32,
    pub syms: u32,
    results: Vec<Expr>,
    span: Span,
}

impl IndexMap {
    /// 解析字符串 `lit`；错误指向它
    pub fn new(lit: &LitStr) -> syn::Result<Self> {
        let bad = |e: Error| Error::new(lit.span(), format!("不是合法的索引映射 `{}`：{e}", lit.value()));
        let mut m: Self = syn::parse_str(&lit.value()).map_err(bad)?;
        m.span = lit.span();
        Ok(m)
    }

    /// 构造它的代码
    pub fn tokens(&self, root: &TokenStream) -> syn::Result<TokenStream> {
        let (dims, syms) = (self.dims, self.syms);
        let results = self.results.iter().map(|e| self.expr(root, e)).collect::<syn::Result<Vec<_>>>()?;
        Ok(quote!(#root::AffineMap { dims: #dims, syms: #syms, results: ::std::vec![#(#results),*] }))
    }

    fn expr(&self, root: &TokenStream, e: &Expr) -> syn::Result<TokenStream> {
        let bad = |what: &str| Error::new(self.span, format!("索引映射里{what}"));
        match e {
            Expr::Paren(p) => self.expr(root, &p.expr),
            Expr::Lit(ExprLit { lit: Lit::Int(n), .. }) => {
                let n: i64 = n.base10_parse()?;
                Ok(quote!(#root::AffineExpr::Const(#n)))
            }
            Expr::Path(p) => {
                let name = p.path.require_ident()?.to_string();
                let at = |c: char, n: u32| name.strip_prefix(c).and_then(|i| i.parse::<u32>().ok()).filter(|i| *i < n);
                match (at('d', self.dims), at('s', self.syms)) {
                    (Some(i), _) => Ok(quote!(#root::AffineExpr::Dim(#i))),
                    (_, Some(i)) => Ok(quote!(#root::AffineExpr::Sym(#i))),
                    _ => Err(bad(&format!("没有声明 `{name}`"))),
                }
            }
            Expr::Binary(b) => {
                let (l, r) = (self.expr(root, &b.left)?, self.expr(root, &b.right)?);
                // 经 `add` / `mul` 构造，化简规则只有 `AffineExpr` 那一份
                match b.op {
                    BinOp::Add(_) => Ok(quote!(#l.add(#r))),
                    BinOp::Mul(_) => Ok(quote!(#l.mul(#r))),
                    _ => Err(bad("只能用 `+` 与 `*`")),
                }
            }
            _ => Err(bad("只能写维度、符号、整数、`+`、`*`")),
        }
    }
}

/// 依次叫 `<c>0`、`<c>1`、.. 的名字表，返回个数
fn names(input: ParseStream, c: char) -> syn::Result<u32> {
    let list = Punctuated::<Ident, Token![,]>::parse_terminated(input)?;
    for (i, n) in list.iter().enumerate() {
        if *n != format!("{c}{i}") {
            return Err(Error::new(n.span(), format!("第 {i} 个应当叫 `{c}{i}`，写的是 `{n}`")));
        }
    }
    Ok(list.len() as u32)
}

impl Parse for IndexMap {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let (d, s, r);
        parenthesized!(d in input);
        let dims = names(&d, 'd')?;
        let syms = if input.peek(syn::token::Bracket) {
            bracketed!(s in input);
            names(&s, 's')?
        } else {
            0
        };
        input.parse::<Token![->]>()?;
        parenthesized!(r in input);
        let results = Punctuated::<Expr, Token![,]>::parse_terminated(&r)?.into_iter().collect();
        Ok(Self { dims, syms, results, span: Span::call_site() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(s: &str) -> syn::Result<String> {
        IndexMap::new(&LitStr::new(s, Span::call_site()))?.tokens(&quote!(r)).map(|t| t.to_string().replace(' ', ""))
    }

    #[test]
    fn dims_syms_results() {
        let c = code("(d0, d1)[s0] -> (d0 * s0 + d1, 0)").unwrap();
        assert!(c.contains("dims:2u32") && c.contains("syms:1u32"), "{c}");
        assert!(c.contains("Dim(0u32).mul(r::AffineExpr::Sym(0u32)).add(r::AffineExpr::Dim(1u32))") && c.contains("Const(0i64)"), "{c}");
        let c = code("() -> ()").unwrap();
        assert!(c.contains("dims:0u32") && c.contains("vec![]"), "{c}");
    }

    #[test]
    fn rejects_bad_maps() {
        for bad in ["", "(d0) -> (d1)", "(d0 -> (d0)", "(d0) (d0)", "(d0)[s0] -> (s1)", "(d1) -> (d1)", "(d0) -> (d0 - 1)", "(d0) -> (d0) x"] {
            assert!(code(bad).is_err(), "`{bad}` 应当报错");
        }
    }
}
