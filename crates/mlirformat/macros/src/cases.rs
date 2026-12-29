//! `#[derive(mlir::Cases)]`：枚举属性的取值表（关键字与整数），实现 `mlirformat::Cases` 与 `Default`（第一个取值）。
//!
//! 关键字默认是变体名，`#[case = "false"]` 改写；整数默认按声明顺序从 0 起，显式判别值（`= 4`）优先。
//! 枚举上的 `#[cases(dialect = "tosa.nan_mode")]` / `#[cases(int = "i32")]` 是它作属性时的存法
//! （方言属性 / 整数属性的类型），用到它的字段就不必各写一遍。`#[cases(attr = .., angle = ..)]` 由 `#[mlir::attr]` 写上。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Expr, ExprLit, Fields, Lit, Meta};

pub fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let root = &crate::root::root();
    let input: DeriveInput = syn::parse2(item)?;
    let Data::Enum(e) = &input.data else { return Err(Error::new_spanned(&input, "`Cases` 只用于枚举")) };
    let name = &input.ident;
    let (mut dialect, mut int, mut attr, mut angle) = (None, None, None, false);
    for a in input.attrs.iter().filter(|a| a.path().is_ident("cases")) {
        a.parse_nested_meta(|m| {
            if m.path.is_ident("angle") {
                angle = m.value()?.parse::<syn::LitBool>()?.value;
                return Ok(());
            }
            let v: syn::LitStr = m.value()?.parse()?;
            if m.path.is_ident("dialect") {
                dialect = Some(v.value());
            } else if m.path.is_ident("int") {
                int = Some(v.value());
            } else if m.path.is_ident("attr") {
                attr = Some(v.value());
            } else {
                return Err(m.error("`#[cases(..)]` 只有 `dialect`、`int`"));
            }
            Ok(())
        })?;
    }
    let opt = |s: &Option<String>| match s {
        Some(s) => quote!(::core::option::Option::Some(#s)),
        None => quote!(::core::option::Option::None),
    };
    let (dialect, int) = (opt(&dialect), opt(&int));
    let attr = match &attr {
        Some(name) => quote!(::core::option::Option::Some(#root::EnumAttr { name: #name, angle: #angle })),
        None => quote!(::core::option::Option::None),
    };
    let (mut words, mut values, mut idents) = (Vec::new(), Vec::new(), Vec::new());
    let mut next: i64 = 0;
    for v in &e.variants {
        if !matches!(v.fields, Fields::Unit) {
            return Err(Error::new_spanned(v, "`Cases` 的变体不能带字段"));
        }
        if let Some((_, d)) = &v.discriminant {
            next = match d {
                Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) => i.base10_parse()?,
                Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => match &*u.expr {
                    Expr::Lit(ExprLit { lit: Lit::Int(i), .. }) => -i.base10_parse::<i64>()?,
                    _ => return Err(Error::new_spanned(d, "判别值须为整数")),
                },
                _ => return Err(Error::new_spanned(d, "判别值须为整数")),
            };
        }
        let mut word = v.ident.to_string();
        for a in &v.attrs {
            if a.path().is_ident("case")
                && let Meta::NameValue(nv) = &a.meta
                && let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &nv.value
            {
                word = s.value();
            }
        }
        words.push(word);
        values.push(next);
        idents.push(&v.ident);
        next += 1;
    }
    let first = idents.first().ok_or_else(|| Error::new_spanned(&input, "`Cases` 至少要有一个变体"))?;
    Ok(quote! {
        impl ::core::default::Default for #name {
            fn default() -> Self {
                Self::#first
            }
        }

        impl #root::Cases for #name {
            const CASES: &'static [(&'static str, i64)] = &[#((#words, #values)),*];
            const DIALECT: ::core::option::Option<&'static str> = #dialect;
            const INT: ::core::option::Option<&'static str> = #int;
            const ATTR: ::core::option::Option<#root::EnumAttr> = #attr;

            fn index(self) -> i64 {
                match self {
                    #(Self::#idents => #values,)*
                }
            }

            fn from_index(i: i64) -> ::core::option::Option<Self> {
                match i {
                    #(#values => ::core::option::Option::Some(Self::#idents),)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    })
}
