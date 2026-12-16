//! 单字段读取：每个 operand / successor 字段，以及原样存属性（不需解码）的 property 字段，生成 `<字段>_of(ssa, op)`，按槽位序号直接从 op 取这一个字段，
//! 不经 `from_op` 转出整个结构体（别名层、简化控制流等热路径只要一两个字段）。序号写死在生成代码里，调用处只写字段名。
//! 都是 `#[inline]`：不被调用就不在 mlirformat 里生成机器码，冷编只多类型检查。

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::{Arity, Role, Schema};

/// `impl Op { pub fn <字段>_of(..) }`；没有 operand / successor 字段时为空
pub(super) fn field_readers(s: &Schema) -> TokenStream {
    let (ident, name) = (&s.ident, &s.op);
    let mut fns = Vec::new();
    for (kind, list, part, seg, item) in [
        ("operand", quote!(o.operands()), quote!(Operands), "operandSegmentSizes", quote!(::mliruno::context::ValueId)),
        ("successor", quote!(o.successors()), quote!(Successors), "", quote!(::mliruno::context::BlockId)),
    ] {
        let fields: Vec<_> = s.fields.iter().filter(|f| if kind == "operand" { matches!(f.role, Role::Operand { .. }) } else { matches!(f.role, Role::Successor) }).collect();
        let n = fields.len();
        let single = fields.iter().all(|f| f.arity == Arity::One);
        for (k, f) in fields.iter().enumerate() {
            let fname = format_ident!("{}_of", f.ident.to_string().trim_start_matches("r#"));
            let doc = format!("字段 `{}`（第 {k} 个 {kind} 组）：`op` 不是 `{name}` 时为 `None`。按槽位序号直接读，不转整个结构体", f.ident);
            // 这一组在平铺列表里的区间
            let range = if single {
                quote!(let (__s, __e) = (#k, #k + 1);)
            } else {
                quote! {
                    let __g = o.group_sizes(::mliruno::context::Part::#part);
                    let (__s, __e) = if __g.len() == #n {
                        let __s: usize = __g[..#k].iter().map(|&x| x as usize).sum();
                        (__s, __s + __g[#k] as usize)
                    } else {
                        o.groups(ssa.interners(), ::mliruno::context::Part::#part, <#ident as ::mliruno::context::Op<'_>>::SLOTS, #seg)?[#k]
                    };
                }
            };
            let (ret, take) = match f.arity {
                Arity::One => (quote!(#item), quote!(#list.get(__s).copied().filter(|_| __e == __s + 1))),
                Arity::Optional => (quote!(::core::option::Option<#item>), quote!(#list.get(__s..__e).map(|__v| __v.first().copied()))),
                Arity::Variadic => (quote!(&'s [#item]), quote!(#list.get(__s..__e))),
            };
            fns.push(quote! {
                #[doc = #doc]
                #[inline]
                pub fn #fname<'s>(ssa: &'s ::mliruno::format::SsaCfg<'_>, op: ::mliruno::context::OpId) -> ::core::option::Option<#ret> {
                    let o = ssa.op(op).data();
                    if &**o.name() != #name {
                        return ::core::option::Option::None;
                    }
                    #range
                    #take
                }
            });
        }
    }
    // 原样存属性的 property（`Attribute` / `Option<Attribute>`）：借驻留表里的属性，不拷贝；缺席时为 `None`（不补缺省值）
    for (k, f) in s.fields.iter().filter(|f| matches!(f.role, Role::Prop { .. })).enumerate() {
        let ty = f.ty.clone();
        let ts = quote!(#ty).to_string().replace(' ', "");
        // 开关（`bool`）：解码只是看有没有 / 真假，同 `from_op`（缺席时看同名可丢弃属性）
        if ts == "bool" {
            let fname = format_ident!("{}_of", f.ident.to_string().trim_start_matches("r#"));
            let (sp, pname) = (super::spec(f), &f.name);
            let pname = match &f.role { Role::Prop { name, .. } => name.clone(), _ => pname.clone() };
            let doc = format!("开关 `{}`：`op` 不是 `{name}` 时为 `None`。只解码这一个字段，不转整个结构体", f.ident);
            fns.push(quote! {
                #[doc = #doc]
                #[inline]
                pub fn #fname(ssa: &::mliruno::format::SsaCfg<'_>, op: ::mliruno::context::OpId) -> ::core::option::Option<bool> {
                    let o = ssa.op(op).data();
                    if &**o.name() != #name {
                        return ::core::option::Option::None;
                    }
                    let __itn = ssa.interners();
                    let __a: ::core::option::Option<&::mliruno::context::Attribute<'_>> = match o.prop_at(#k) {
                        ::core::option::Option::Some(__a) => ::core::option::Option::Some(__itn.legacy_attr(__a)),
                        ::core::option::Option::None => o.attr(__itn, #pname),
                    };
                    <bool as ::mliruno::format::PropValue>::from_attr(__a, &#sp).ok()
                }
            });
            continue;
        }
        if ts != "Attribute<'static>" && ts != "Option<Attribute<'static>>" && !ts.ends_with("::Attribute<'static>") && !ts.ends_with("::Attribute<'static>>") {
            continue;
        }
        let fname = format_ident!("{}_of", f.ident.to_string().trim_start_matches("r#"));
        let doc = format!("property `{}`（原样存的属性，借驻留表里的，不拷贝）：`op` 不是 `{name}` 或它缺席时为 `None`（不补缺省值）", f.ident);
        fns.push(quote! {
            #[doc = #doc]
            #[inline]
            pub fn #fname<'s>(ssa: &'s ::mliruno::format::SsaCfg<'_>, op: ::mliruno::context::OpId) -> ::core::option::Option<&'s ::mliruno::context::Attribute<'static>> {
                let o = ssa.op(op).data();
                if &**o.name() != #name {
                    return ::core::option::Option::None;
                }
                o.prop_at(#k).map(|__a| ssa.interners().legacy_attr(__a))
            }
        });
    }
    if fns.is_empty() {
        return TokenStream::new();
    }
    quote! {
        impl #ident {
            #(#fns)*
        }
    }
}
