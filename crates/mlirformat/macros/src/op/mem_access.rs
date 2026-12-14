//! 访存事实：按 `traits(..)` 里的 `Reads` / `Writes` / `ReadsBytes` / `WritesBytes` / `Ordered` / `AliasScopes`
//! 生成 `mlirformat::MemAccess` 的实现（写法见 `mlirformat::MemAccess` 的文档）。没有这几项的 op 不生成。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Ident};

use super::verify::Item;
use super::{Arity, Role, Schema};

/// 访存事实的项名；`verify` 不把它们当作结构约束
pub const NAMES: [&str; 6] = ["Reads", "Writes", "ReadsBytes", "WritesBytes", "Ordered", "AliasScopes"];

/// `MemAccess` 的实现；没有访存项时为空
pub fn expand(s: &Schema, items: &[Item]) -> syn::Result<TokenStream> {
    let list = |name: &'static str| items.iter().filter(move |(c, _, _)| c == name).filter_map(|(c, _, a)| a.as_ref().map(|a| (c, a)));
    if !items.iter().any(|(c, _, a)| a.is_some() && NAMES.iter().any(|n| c == n)) {
        return Ok(quote!());
    }
    // 单个 operand 字段
    let operand = |c: &Ident, id: &Ident| -> syn::Result<()> {
        match s.by_ident(id) {
            Some(f) if matches!(f.role, Role::Operand { .. }) && f.arity == Arity::One => Ok(()),
            _ => Err(Error::new(id.span(), format!("{c}: `{id}` 要是单个 operand 字段"))),
        }
    };
    let ordered = match list("Ordered").next() {
        None => quote!(false),
        Some((c, fs)) => {
            let mut parts = Vec::new();
            for id in fs {
                let Some(f) = s.by_ident(id).filter(|f| matches!(f.role, Role::Prop { .. })) else {
                    return Err(Error::new(id.span(), format!("{c}: `{id}` 要是属性字段")));
                };
                let _ = f;
                parts.push(quote!(::mliruno::format::OrderedFlag::is_set(&self.#id)));
            }
            quote!(#(#parts)||*)
        }
    };
    let (scopes, noalias) = match list("AliasScopes").next() {
        None => (quote!(::core::option::Option::None), quote!(::core::option::Option::None)),
        Some((c, fs)) => {
            let [a, b] = fs.as_slice() else { return Err(Error::new(c.span(), "AliasScopes(所属域, 不重叠域)")) };
            (quote!(::core::clone::Clone::clone(&self.#a)), quote!(::core::clone::Clone::clone(&self.#b)))
        }
    };
    let mut pushes = Vec::new();
    for (name, kind, bytes) in [("Reads", quote!(Read), false), ("Writes", quote!(Write), false), ("ReadsBytes", quote!(Read), true), ("WritesBytes", quote!(Write), true)] {
        for (c, fs) in list(name) {
            let [addr, what] = fs.as_slice() else { return Err(Error::new(c.span(), format!("{name}(地址, {})", if bytes { "长度" } else { "值" }))) };
            operand(c, addr)?;
            let size = if bytes {
                match s.by_ident(what) {
                    Some(f) if matches!(f.role, Role::Prop { .. }) => quote!(::mliruno::format::AccessSize::of_attr(&self.#what)),
                    _ => {
                        operand(c, what)?;
                        quote!(::mliruno::format::AccessSize::Bytes(self.#what))
                    }
                }
            } else {
                match s.by_ident(what) {
                    Some(f) if matches!(f.role, Role::Operand { .. }) && f.arity == Arity::One => {
                        quote!(::mliruno::format::AccessSize::Type(::mliruno::context::IntoStatic::into_static(ssa.value(self.#what).ty().clone())))
                    }
                    Some(f) if matches!(f.role, Role::Result { .. }) && f.arity == Arity::One && !f.reg => {
                        quote!(::mliruno::format::AccessSize::Type(::core::clone::Clone::clone(&self.#what)))
                    }
                    _ => return Err(Error::new(what.span(), format!("{c}: `{what}` 要是单个 operand 或结果字段"))),
                }
            };
            pushes.push(quote! {
                out.push(::mliruno::format::Access {
                    kind: ::mliruno::format::AccessKind::#kind,
                    addr: self.#addr,
                    size: #size,
                    ordered: __ordered,
                    alias_scopes: #scopes,
                    noalias_scopes: #noalias,
                });
            });
        }
    }
    let ident = &s.ident;
    Ok(quote! {
        impl ::mliruno::format::MemAccess for #ident {
            fn mem_access(&self, ssa: &::mliruno::format::SsaCfg<'_>, out: &mut ::std::vec::Vec<::mliruno::format::Access>) {
                let _ = ssa;
                let __ordered = #ordered;
                #(#pushes)*
            }
        }
    })
}
