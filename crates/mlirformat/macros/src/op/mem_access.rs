//! 访存事实：把 `traits(..)` 里的访存项记成数据 `MemAccess::ITEMS`（`mlirformat::MemItem` 的列表，槽位下标指 `Op::SLOTS`），
//! 由 `mlirformat::MemItem::accesses` 照它读出访存（写法见 `mlirformat::MemAccess` 的文档）。这里只把字段名换成下标，
//! 顺带在编译期查字段对不对（地址要是单个 operand、条件要是属性等）。没有访存项的 op 生成空实现（"未声明"）。

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Ident};

use super::verify::Item;
use super::{Arity, Field, Role, Schema};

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

/// `MemAccess` 的实现：`ITEMS` 为声明的访存项
pub fn expand(s: &Schema, items: &[Item]) -> syn::Result<TokenStream> {
    let ident = &s.ident;
    if !items.iter().any(|(c, _, _)| NAMES.iter().any(|n| c == n)) {
        return Ok(quote!(impl ::mliruno::format::MemAccess for #ident {}));
    }
    // `CustomMemAccess`：op 旁手写 `impl MemAccess`（访存位置靠属性算、或条件放不进字段的）
    if items.iter().any(|(c, _, _)| c == "CustomMemAccess") {
        return Ok(quote!());
    }
    let m = quote!(::mliruno::format);
    let list = |name: &'static str| items.iter().filter(move |(c, _, _)| c == name);
    let field = |id: &Ident| s.by_ident(id);
    let slot = |f: &Field| u8::try_from(f.slot).map_err(|_| Error::new(f.ident.span(), "槽位下标超出 u8"));
    // 第几个结果（之前的结果字段都是单个）
    let result_at = |f: &Field| -> syn::Result<u8> {
        let i = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. })).position(|g| g.ident == f.ident).unwrap_or(0);
        u8::try_from(i).map_err(|_| Error::new(f.ident.span(), "结果下标超出 u8"))
    };
    // 单个 operand 字段
    let operand = |c: &Ident, id: &Ident| -> syn::Result<u8> {
        match field(id) {
            Some(f) if matches!(f.role, Role::Operand { .. }) && f.arity == Arity::One => slot(f),
            _ => Err(Error::new(id.span(), format!("{c}: `{id}` 要是单个 operand 字段"))),
        }
    };
    // 条件字段：按字段类型定"成立"的判法（同字段读出来的值）
    let cond = |c: &Ident, id: &Ident| -> syn::Result<TokenStream> {
        let Some(f) = field(id).filter(|f| matches!(f.role, Role::Prop { .. })) else {
            return Err(Error::new(id.span(), format!("{c}: `{id}` 要是属性字段")));
        };
        let k = slot(f)?;
        let ty = quote::ToTokens::to_token_stream(&f.ty).to_string().replace(' ', "");
        Ok(match ty.as_str() {
            "bool" => quote!(#m::MemCond::Flag(#k)),
            "Attribute<'static>" => quote!(#m::MemCond::Value(#k)),
            t if t.starts_with("Option<") && !t.starts_with("Option<Attribute") => quote!(#m::MemCond::Present(#k)),
            _ => return Err(Error::new(id.span(), format!("{c}: 条件字段 `{id}` 要是 `bool`、`Attribute` 或 `Option<枚举>`"))),
        })
    };
    // 一组值：operand 字段（单个 / 可选 / 可变个数）或单个结果
    let vals = |c: &Ident, x: &Ident| -> syn::Result<TokenStream> {
        match field(x) {
            Some(f) if matches!(f.role, Role::Operand { .. }) => {
                let k = slot(f)?;
                Ok(quote!(#m::MemVals::Operands(#k)))
            }
            Some(f) if matches!(f.role, Role::Result { .. }) => {
                if f.arity != Arity::One {
                    return Err(Error::new(x.span(), format!("{c}: 结果字段 `{x}` 要是单个")));
                }
                let i = result_at(f)?;
                Ok(quote!(#m::MemVals::Result(#i)))
            }
            _ => Err(Error::new(x.span(), format!("{c}: `{x}` 要是 operand 或结果字段"))),
        }
    };
    let mut out = Vec::new();
    // 只看第一个 `Ordered` / `AliasScopes`
    if let Some((c, _, fs)) = list("Ordered").next() {
        for id in fs.as_deref().unwrap_or_default() {
            let k = cond(c, id)?;
            out.push(quote!(#m::MemItem::Ordered(#k)));
        }
    }
    if let Some((c, _, fs)) = list("AliasScopes").next() {
        let Some([a, b]) = fs.as_deref() else { return Err(Error::new(c.span(), "AliasScopes(所属域, 不重叠域)")) };
        let mut ks = Vec::new();
        for id in [a, b] {
            match field(id) {
                Some(f) if matches!(f.role, Role::Prop { .. }) && quote::ToTokens::to_token_stream(&f.ty).to_string().replace(' ', "") == "Option<Attribute<'static>>" => ks.push(slot(f)?),
                _ => return Err(Error::new(id.span(), format!("AliasScopes: `{id}` 要是 `Option<Attribute>` 属性字段"))),
            }
        }
        let (a, b) = (ks[0], ks[1]);
        out.push(quote!(#m::MemItem::AliasScopes { scopes: #a, noalias: #b }));
    }
    // 读 / 写某处（次序同访问压入的次序）
    for (name, write, bytes) in [("Reads", false, false), ("Writes", true, false), ("ReadsBytes", false, true), ("WritesBytes", true, true)] {
        for (c, _, fs) in list(name) {
            let fs = fs.as_deref().unwrap_or_default();
            // 单参数：整个对象，只算缓冲区类型的值
            if let ([x], false) = (fs, bytes) {
                let v = vals(c, x)?;
                out.push(quote!(#m::MemItem::Whole { vals: #v, write: #write }));
                continue;
            }
            let [addr, what] = fs else { return Err(Error::new(c.span(), format!("{name}(地址, {})", if bytes { "长度" } else { "值" }))) };
            let addr = operand(c, addr)?;
            let size = match field(what) {
                Some(f) if bytes && matches!(f.role, Role::Prop { .. }) => {
                    if quote::ToTokens::to_token_stream(&f.ty).to_string().replace(' ', "") != "Attribute<'static>" {
                        return Err(Error::new(what.span(), format!("{c}: 长度属性 `{what}` 要是 `Attribute` 字段")));
                    }
                    let k = slot(f)?;
                    quote!(#m::MemSize::BytesAttr(#k))
                }
                _ if bytes => {
                    let k = operand(c, what)?;
                    quote!(#m::MemSize::Bytes(#k))
                }
                Some(f) if matches!(f.role, Role::Operand { .. }) && f.arity == Arity::One => {
                    let k = slot(f)?;
                    quote!(#m::MemSize::OperandType(#k))
                }
                Some(f) if matches!(f.role, Role::Result { .. }) && f.arity == Arity::One && !f.reg => {
                    let i = result_at(f)?;
                    quote!(#m::MemSize::ResultType(#i))
                }
                _ => return Err(Error::new(what.span(), format!("{c}: `{what}` 要是单个 operand 或结果字段"))),
            };
            out.push(quote!(#m::MemItem::At { addr: #addr, size: #size, write: #write }));
        }
    }
    // 分配 / 释放
    for (c, _, fs) in list("Allocates").chain(list("AllocatesScoped")) {
        let scoped = c == "AllocatesScoped";
        let Some([r]) = fs.as_deref() else { return Err(Error::new(c.span(), format!("{c}(结果)"))) };
        let Some(f) = field(r).filter(|f| matches!(f.role, Role::Result { .. }) && f.arity == Arity::One) else {
            return Err(Error::new(r.span(), format!("{c}: `{r}` 要是单个结果字段")));
        };
        let i = result_at(f)?;
        out.push(quote!(#m::MemItem::Alloc { result: #i, scoped: #scoped }));
    }
    for (c, _, fs) in list("Frees") {
        let Some([x]) = fs.as_deref() else { return Err(Error::new(c.span(), "Frees(操作数)")) };
        let v = vals(c, x)?;
        out.push(quote!(#m::MemItem::Free(#v)));
    }
    // 不特定位置：可带一个条件字段
    for (name, write, volatile) in [("ReadsAny", false, false), ("WritesAny", true, false), ("VolatileRead", false, true), ("VolatileWrite", true, true)] {
        for (c, _, fs) in list(name) {
            let k = match fs.as_deref().unwrap_or_default() {
                [] => quote!(::core::option::Option::None),
                [f] => {
                    let k = cond(c, f)?;
                    quote!(::core::option::Option::Some(#k))
                }
                _ => return Err(Error::new(c.span(), format!("{name} 至多一个条件字段"))),
            };
            out.push(quote!(#m::MemItem::Any { write: #write, volatile: #volatile, cond: #k }));
        }
    }
    Ok(quote! {
        impl ::mliruno::format::MemAccess for #ident {
            const ITEMS: &'static [::mliruno::format::MemItem] = &[#(#out),*];
        }
    })
}
