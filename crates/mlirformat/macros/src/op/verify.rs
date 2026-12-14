//! op 自己的约束（SPEC 6.4 / 12.13）：按 `traits(..)` 生成 `IRVerify::ir_verify` 的函数体。
//!
//! 生成的语句在 `&self`、`ctx`、`ssa: &SsaCfg`、`op: OpId`（自己的 id）之下求值，返回 `Result<(), String>`：
//! 1. 先是全部类型约束项 `约束名(字段, ..)`（同 ODS 先查操作数、结果的类型）：字段是 operand 时查它的值的类型，是结果时查字段里的类型；
//!    约束名是 `mlirformat::TypeConstraint` 的变体，报错 "operand #k must be .., but got '..'"（k 为第几个 operand / 结果字段）；
//! 2. 其余的项按写的次序（MLIR 里 ODS 的谓词、trait、接口、手写的校验各有先后，写的次序就是检查的次序）：
//!    - `AllTypesMatch(a, b, ..)`：各字段类型相同；
//!    - 无参的 trait 位：`mlirformat::OpTypes` 上同名的方法（`SameOperandsAndResultShape` → `same_operands_and_result_shape`）；
//!      没有检查的 trait 位（`NoMemoryEffect` 等）不生成；
//!    - 其余带参数的项 `名字(字段, ..)`：`<名字 as mlirformat::Constraint<_>>::check(ctx, ssa, op, (&self.字段, ..))`。

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error, Ident};

use super::{Arity, Field, Role, Schema};

/// 类型约束名（`mlirformat::TypeConstraint` 的变体）；其余带参数的项是结构约束
const TYPE_CONSTRAINTS: [&str; 9] = [
    "I1",
    "BoolLike",
    "SignlessIntegerOrIndex",
    "FloatLike",
    "SignlessIntegerOrIndexLike",
    "NonZeroSignlessIntegerOrIndexLike",
    "SignlessFixedWidthIntegerLike",
    "IndexCastLike",
    "BitcastLike",
];

/// 有检查方法的 trait 位（无参）
const TRAIT_CHECKS: [(&str, &str); 7] = [
    ("SameTypeOperands", "same_type_operands"),
    ("SameOperandsShape", "same_operands_shape"),
    ("SameOperandsAndResultShape", "same_operands_and_result_shape"),
    ("SameOperandsElementType", "same_operands_element_type"),
    ("SameOperandsAndResultElementType", "same_operands_and_result_element_type"),
    ("SameOperandsAndResultType", "same_operands_and_result_type"),
    ("Elementwise", "elementwise"),
];

/// traits(..) 里的一项：名字，带参数时是参数（字段）
pub type Item = (Ident, Option<Vec<Ident>>);

/// 校验函数体；`items` 是 traits(..) 里的项，按写的次序
pub fn body(s: &Schema, items: &[Item]) -> syn::Result<TokenStream> {
    let operands: Vec<&Field> = s.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).collect();
    let results: Vec<&Field> = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. }) && !f.reg).collect();
    let is_type = |c: &Ident| TYPE_CONSTRAINTS.iter().any(|t| c == t);
    let mut stmts = Vec::new();
    for (c, fields) in items.iter().filter_map(|(c, f)| Some((c, f.as_ref()?))).filter(|(c, _)| is_type(c)) {
        for id in fields {
            let (what, k, f) = if let Some(k) = operands.iter().position(|f| f.ident == *id) {
                ("operand", k, operands[k])
            } else if let Some(k) = results.iter().position(|f| f.ident == *id) {
                ("result", k, results[k])
            } else {
                return Err(Error::new(id.span(), format!("{c}: `{id}` 不是 operand 或（非寄存器的）结果字段")));
            };
            let check = |ty: TokenStream| quote!(::mliruno::format::TypeConstraint::#c.check(#what, #k, #ty)?;);
            stmts.push(match (what, f.arity) {
                ("operand", Arity::One) => check(quote!(ssa.value(self.#id).ty())),
                ("operand", Arity::Optional) => {
                    let c = check(quote!(ssa.value(*__v).ty()));
                    quote!(if let ::core::option::Option::Some(__v) = &self.#id { #c })
                }
                ("operand", Arity::Variadic) => {
                    let c = check(quote!(ssa.value(*__v).ty()));
                    quote!(for __v in &self.#id { #c })
                }
                (_, Arity::One) => check(quote!(&self.#id)),
                (_, Arity::Optional) => {
                    let c = check(quote!(__t));
                    quote!(if let ::core::option::Option::Some(__t) = &self.#id { #c })
                }
                (_, Arity::Variadic) => {
                    let c = check(quote!(__t));
                    quote!(for __t in &self.#id { #c })
                }
            });
        }
    }
    // 单个字段的类型：operand 取值的类型，结果取字段；有可选 / 可变个数字段的 `AllTypesMatch` 组不查
    let one_ty = |id: &Ident| -> Option<TokenStream> {
        if let Some(f) = operands.iter().find(|f| f.ident == *id).filter(|f| f.arity == Arity::One) {
            let i = &f.ident;
            return Some(quote!(ssa.value(self.#i).ty()));
        }
        let f = results.iter().find(|f| f.ident == *id).filter(|f| f.arity == Arity::One)?;
        let i = &f.ident;
        Some(quote!(&self.#i))
    };
    // trait 位的检查要全部操作数、结果的类型，用到时建一次
    let mut types_built = false;
    for (c, args) in items {
        match args {
            Some(_) if is_type(c) => {}
            Some(m) if c == "AllTypesMatch" => {
                let names = m.iter().map(|x| s.by_ident(x).map_or_else(|| x.to_string(), |f| f.name.clone())).collect::<Vec<_>>().join(", ");
                let msg = format!("failed to verify that all of {{{names}}} have same type");
                let Some(tys) = m.iter().map(one_ty).collect::<Option<Vec<_>>>() else { continue };
                let (first, rest) = (&tys[0], &tys[1..]);
                stmts.push(quote! {
                    let __first = #first;
                    if #(*__first != *#rest)||* {
                        return ::core::result::Result::Err(::std::string::String::from(#msg));
                    }
                });
            }
            Some(ops) if c == "HasParent" => stmts.push(has_parent(ops)),
            // 访存事实（见 `mem_access.rs`），不是约束
            Some(_) if super::mem_access::NAMES.iter().any(|n| c == n) => {}
            Some(fields) => {
                for id in fields {
                    if s.by_ident(id).is_none() {
                        return Err(Error::new(id.span(), format!("{c}: 没有字段 `{id}`")));
                    }
                }
                stmts.push(quote!(<#c as ::mliruno::format::Constraint<_>>::check(ctx, ssa, op, (#(&self.#fields,)*))?;));
            }
            None if c == "SingleBlock" || c == "NoRegionArguments" => {
                let no_terminator = items.iter().any(|(t, a)| a.is_none() && t == "NoTerminator");
                stmts.push(regions(s, &c.to_string(), no_terminator));
            }
            None => {
                let Some((_, m)) = TRAIT_CHECKS.iter().find(|(t, _)| c == t) else { continue };
                if !types_built {
                    stmts.push(op_types(&operands, &results));
                    types_built = true;
                }
                let m = format_ident!("{m}");
                stmts.push(quote!(__types.#m()?;));
            }
        }
    }
    if stmts.is_empty() {
        return Ok(quote! {
            let _ = ssa;
            ::core::result::Result::Ok(())
        });
    }
    Ok(quote! {
        #(#stmts)*
        ::core::result::Result::Ok(())
    })
}

/// `HasParent(A, B, ..)`：父 op 是这几种 op 之一（参数是 op 类型，不是字段）；报错同上游
fn has_parent(ops: &[Ident]) -> TokenStream {
    let name = |t: &Ident| quote!(::std::format!("{}.{}", <#t as ::mliruno::context::Op<'_>>::DIALECT, <#t as ::mliruno::context::Op<'_>>::NAME));
    let msg = if let [one] = ops {
        let n = name(one);
        quote!(::std::format!("expects parent op '{}'", #n))
    } else {
        let names = ops.iter().map(name);
        quote!(::std::format!("expects parent op to be one of '{}'", [#(#names),*].join(", ")))
    };
    quote! {
        if !ssa.op(op).parent_op().is_some_and(|__p| #(ssa.op(__p).is::<#ops>())||*) {
            return ::core::result::Result::Err(#msg);
        }
    }
}

/// 对每个 region（按字段次序编号）的检查：`SingleBlock` 至多一个块、块非空（`NoTerminator` 时可空），
/// `NoRegionArguments` 入口块没有参数；报错同上游
fn regions(s: &Schema, trait_: &str, no_terminator: bool) -> TokenStream {
    let check = match trait_ {
        "SingleBlock" => {
            let empty = if no_terminator {
                quote!()
            } else {
                quote! {
                    if __blocks.first().is_some_and(|b| ssa.block(*b).first_op().is_none()) {
                        return ::core::result::Result::Err(::std::string::String::from("expects a non-empty block"));
                    }
                }
            };
            quote! {
                let __blocks = ssa.region(__r).blocks();
                if __blocks.len() > 1 {
                    return ::core::result::Result::Err(::std::format!("expects region #{} to have 0 or 1 blocks", __k));
                }
                #empty
            }
        }
        _ => quote! {
            if ssa.region(__r).blocks().first().is_some_and(|b| !ssa.block(*b).args().is_empty()) {
                return ::core::result::Result::Err(::std::format!("region #{} should have no arguments", __k));
            }
        },
    };
    let each = s.fields.iter().filter(|f| matches!(f.role, Role::Region)).map(|f| {
        let i = &f.ident;
        match f.arity {
            Arity::Variadic => quote!(for __r in self.#i.iter().copied() { #check __k += 1; }),
            Arity::Optional => quote!(if let ::core::option::Option::Some(__r) = self.#i { #check __k += 1; }),
            Arity::One => quote!({ let __r = self.#i; #check __k += 1; }),
        }
    });
    quote! {
        {
            let mut __k = 0usize;
            #(#each)*
            let _ = __k;
        }
    }
}

/// 建 `__types`：全部操作数与（非寄存器的）结果的类型，按位置平铺
fn op_types(operands: &[&Field], results: &[&Field]) -> TokenStream {
    let push_operand = operands.iter().map(|f| {
        let i = &f.ident;
        match f.arity {
            Arity::One => quote!(__types.operands.push(ssa.value(self.#i).ty());),
            Arity::Optional => quote!(if let ::core::option::Option::Some(__v) = &self.#i { __types.operands.push(ssa.value(*__v).ty()); }),
            Arity::Variadic => quote!(for __v in &self.#i { __types.operands.push(ssa.value(*__v).ty()); }),
        }
    });
    let push_result = results.iter().map(|f| {
        let i = &f.ident;
        match f.arity {
            Arity::One => quote!(__types.results.push(&self.#i);),
            Arity::Optional => quote!(if let ::core::option::Option::Some(__t) = &self.#i { __types.results.push(__t); }),
            Arity::Variadic => quote!(for __t in &self.#i { __types.results.push(__t); }),
        }
    });
    quote! {
        let mut __types = ::mliruno::format::OpTypes { operands: ::std::vec::Vec::new(), results: ::std::vec::Vec::new() };
        #(#push_operand)*
        #(#push_result)*
    }
}
