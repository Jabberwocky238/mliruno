//! 访存事实：按 `traits(..)` 里的访存项生成 `mlirformat::MemAccess` 的实现（写法见 `mlirformat::MemAccess` 的文档）。
//! 每个 op 都生成：没有访存项的为空实现（"未声明"）。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Ident};

use super::verify::Item;
use super::{Arity, Role, Schema};

/// 访存事实的项名；`verify` 不把它们当作结构约束
pub const NAMES: [&str; 14] = [
    "Reads",
    "Writes",
    "ReadsBytes",
    "WritesBytes",
    "Ordered",
    "AliasScopes",
    "Allocates",
    "AllocatesScoped",
    "Frees",
    "ReadsAny",
    "WritesAny",
    "VolatileRead",
    "VolatileWrite",
    "CustomMemAccess",
];

/// `MemAccess` 的实现
pub fn expand(s: &Schema, items: &[Item]) -> syn::Result<TokenStream> {
    let ident = &s.ident;
    let declared = |c: &Ident| NAMES.iter().any(|n| c == n);
    if !items.iter().any(|(c, _, _)| declared(c)) {
        return Ok(quote!(impl ::mliruno::format::MemAccess for #ident {}));
    }
    // `CustomMemAccess`：op 旁手写 `impl MemAccess`（访存位置靠属性算、或条件放不进字段的）
    if items.iter().any(|(c, _, _)| c == "CustomMemAccess") {
        return Ok(quote!());
    }
    let list = |name: &'static str| items.iter().filter(move |(c, _, _)| c == name);
    // 单个 operand 字段
    let operand = |c: &Ident, id: &Ident| -> syn::Result<()> {
        match s.by_ident(id) {
            Some(f) if matches!(f.role, Role::Operand { .. }) && f.arity == Arity::One => Ok(()),
            _ => Err(Error::new(id.span(), format!("{c}: `{id}` 要是单个 operand 字段"))),
        }
    };
    // 字段"成立"的条件
    let flag = |c: &Ident, id: &Ident| -> syn::Result<TokenStream> {
        match s.by_ident(id) {
            Some(f) if matches!(f.role, Role::Prop { .. }) => Ok(quote!(::mliruno::format::OrderedFlag::is_set(&self.#id))),
            _ => Err(Error::new(id.span(), format!("{c}: `{id}` 要是属性字段"))),
        }
    };
    let ordered = match list("Ordered").next() {
        None => quote!(false),
        Some((c, _, fs)) => {
            let fs = fs.as_deref().unwrap_or_default();
            let parts = fs.iter().map(|id| flag(c, id)).collect::<syn::Result<Vec<_>>>()?;
            if parts.is_empty() { quote!(false) } else { quote!(#(#parts)||*) }
        }
    };
    let (scopes, noalias) = match list("AliasScopes").next() {
        None => (quote!(::core::option::Option::None), quote!(::core::option::Option::None)),
        Some((c, _, fs)) => {
            let Some([a, b]) = fs.as_deref() else { return Err(Error::new(c.span(), "AliasScopes(所属域, 不重叠域)")) };
            (quote!(::core::clone::Clone::clone(&self.#a)), quote!(::core::clone::Clone::clone(&self.#b)))
        }
    };
    let mut pushes = Vec::new();
    // 读 / 写某处：带地址与大小
    for (name, kind, bytes) in [("Reads", quote!(read), false), ("Writes", quote!(write), false), ("ReadsBytes", quote!(read), true), ("WritesBytes", quote!(write), true)] {
        for (c, _, fs) in list(name) {
            let fs = fs.as_deref().unwrap_or_default();
            // 单参数：整个对象，只算缓冲区类型的值
            if let ([x], false) = (fs, bytes) {
                pushes.push(each_buffer(s, c, x, quote!(::mliruno::format::Access::#kind(__v, ::mliruno::format::AccessSize::Whole)))?);
                continue;
            }
            let [addr, what] = fs else { return Err(Error::new(c.span(), format!("{name}(地址, {})", if bytes { "长度" } else { "值" }))) };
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
                        let t = f.type_ref(quote!(self.#what));
                        quote!(::mliruno::format::AccessSize::Type(::core::clone::Clone::clone(#t)))
                    }
                    _ => return Err(Error::new(what.span(), format!("{c}: `{what}` 要是单个 operand 或结果字段"))),
                }
            };
            pushes.push(quote! {
                out.push(::mliruno::format::Access {
                    ordered: __ordered,
                    alias_scopes: #scopes,
                    noalias_scopes: #noalias,
                    ..::mliruno::format::Access::#kind(self.#addr, #size)
                });
            });
        }
    }
    // 分配 / 释放
    for (c, _, fs) in list("Allocates").chain(list("AllocatesScoped")) {
        let scoped = c == "AllocatesScoped";
        let Some([r]) = fs.as_deref() else { return Err(Error::new(c.span(), format!("{c}(结果)"))) };
        if !s.by_ident(r).is_some_and(|f| matches!(f.role, Role::Result { .. }) && f.arity == Arity::One) {
            return Err(Error::new(r.span(), format!("{c}: `{r}` 要是单个结果字段")));
        }
        let i = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).position(|f| f.ident == *r).unwrap_or(0);
        pushes.push(quote!(out.push(::mliruno::format::Access::alloc(ssa.op(op).result(#i), #scoped));));
    }
    for (c, _, fs) in list("Frees") {
        let Some([x]) = fs.as_deref() else { return Err(Error::new(c.span(), "Frees(操作数)")) };
        pushes.push(each_buffer(s, c, x, quote!(::mliruno::format::Access::free(__v)))?);
    }
    // 不特定位置：可带一个条件字段
    for (name, ctor, res) in [
        ("ReadsAny", quote!(read_any), quote!(Memory)),
        ("WritesAny", quote!(write_any), quote!(Memory)),
        ("VolatileRead", quote!(read_any), quote!(Volatile)),
        ("VolatileWrite", quote!(write_any), quote!(Volatile)),
    ] {
        for (c, _, fs) in list(name) {
            let push = quote!(out.push(::mliruno::format::Access { ordered: __ordered, ..::mliruno::format::Access::#ctor(::mliruno::format::AccessResource::#res) }););
            pushes.push(match fs.as_deref().unwrap_or_default() {
                [] => push,
                [f] => {
                    let cond = flag(c, f)?;
                    quote!(if #cond { #push })
                }
                _ => return Err(Error::new(c.span(), format!("{name} 至多一个条件字段"))),
            });
        }
    }
    Ok(quote! {
        impl ::mliruno::format::MemAccess for #ident {
            fn mem_access(&self, ssa: &::mliruno::format::SsaCfg<'_>, op: ::mliruno::context::OpId) -> ::core::option::Option<::std::vec::Vec<::mliruno::format::Access>> {
                let _ = (ssa, op);
                let __ordered = #ordered;
                let mut out = ::std::vec::Vec::new();
                #(#pushes)*
                ::core::option::Option::Some(out)
            }
        }
    })
}

/// 字段 `x`（单个 / 可选 / 可变个数的 operand，或单个结果）里类型是缓冲区的值，各做一次 `make`（`__v` 为值）
fn each_buffer(s: &Schema, c: &Ident, x: &Ident, make: TokenStream) -> syn::Result<TokenStream> {
    let Some(f) = s.by_ident(x).filter(|f| matches!(f.role, Role::Operand { .. } | Role::Result { .. })) else {
        return Err(Error::new(x.span(), format!("{c}: `{x}` 要是 operand 或结果字段")));
    };
    if matches!(f.role, Role::Result { .. }) {
        if f.arity != Arity::One {
            return Err(Error::new(x.span(), format!("{c}: 结果字段 `{x}` 要是单个")));
        }
        let i = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).position(|f| f.ident == *x).unwrap_or(0);
        return Ok(quote! {
            let __v = ssa.op(op).result(#i);
            if ::mliruno::format::Access::is_buffer(ssa.value(__v).ty()) {
                out.push(#make);
            }
        });
    }
    let vals = match f.arity {
        Arity::One => quote!(::core::iter::once(self.#x)),
        Arity::Optional => quote!(self.#x.into_iter()),
        Arity::Variadic => quote!(self.#x.iter().copied()),
    };
    Ok(quote! {
        for __v in #vals {
            if ::mliruno::format::Access::is_buffer(ssa.value(__v).ty()) {
                out.push(#make);
            }
        }
    })
}
