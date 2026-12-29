//! op 自己的约束（SPEC 6.4 / 12.13）：按 `traits(..)` 与 `verify(..)` 生成 `IRVerify::ir_verify` 的函数体。
//!
//! 分界：`traits(..)` 只凭结构体与操作数的类型就能判断，约束拿不到 `ssa`；`verify(..)` 要上下文（父 op、region、操作数从哪来）。
//! 生成的语句依次是：
//! 1. 属性约束项 `约束(属性字段)`：`mlirformat::AttrConstraint`，报错 "attribute 'n' failed to satisfy constraint: .."；
//! 2. 类型约束项 `约束名(字段, ..)` / `约束名<参数>(字段, ..)`（同 ODS 依次查全部操作数、再查全部结果）：`mlirformat::TypeConstraint`，
//!    报错 "operand #k must be [variadic of ].., but got '..'"（k 按平铺的位置数）；
//! 3. 分段属性（两个以上可变组的 op，宏自动加）；
//! 4. `traits(..)` 其余的项，按写的次序：
//!    - `AllTypesMatch` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch(a, b, ..)`：`mlirformat::TypeMatch`；
//!    - `TypesMatchWith<X>(from, to)`：`<X as mlirformat::TypesMatchWith>::check`；
//!    - 无参的 trait 位：`mlirformat::OpTypes` 上同名的方法（`SameOperandsAndResultShape` → `same_operands_and_result_shape`）；
//!      没有检查的 trait 位（`NoMemoryEffect` 等）不生成；
//!    - 其余 `名字(字段, ..)`：`<名字 as mlirformat::Constraint<_>>::check(itn, (..))`，操作数与结果传类型、属性传字段；`名字()` 传 `self`；
//! 5. `verify(..)` 的项，按写的次序：`HasParent` / `ParentOneOf(A, ..)` 查父 op，其余是
//!    `<名字 as mlirformat::ContextConstraint<_>>::check(ctx, ssa, op, (&self.字段, ..))`。

use proc_macro2::{TokenStream, TokenTree};
use quote::{format_ident, quote};
use syn::{AngleBracketedGenericArguments, Error, Ident};

use super::{Arity, Field, Role, Schema};

/// 公共类型约束词汇（`mlirformat` 导出的、实现 `TypeConstraint` 的类型，名字同 ODS）：`traits(..)` 里的这些名字（及其泛型参数里出现的）
/// 由宏从 `::mlirformat` 引入；不在表里的名字（方言自己的约束）按写的路径解析。带 `<..>` 的项都是类型约束
const TYPE_CONSTRAINTS: [&str; 90] = [
    "MemRefRankOf",
    "ScalableVectorOfAnyRank", "ScalableVectorOfLengthAndType",
    "TensorOrMemRef",
    "TensorRankOf",
    "AnyShaped",
    "AnyUnrankedMemRef", "AnyRankedOrUnrankedMemRef", "AnyNon0RankedMemRef", "AnyNon0RankedOrUnrankedMemRef", "StaticShapeMemRefOf", "AnyStaticShapeMemRef", "AnyStridedMemRef", "AnyStridedMemRefOfRank",
    "AnyNon0RankedOrUnrankedTensor", "AnyNon0RankedTensor", "AnyStaticShapeTensor", "AnyUnrankedTensor", "StaticShapeTensorOf",
    "AnyTypeOf", "AnyType", "I", "I1", "I8", "I16", "I32", "I64", "I128", "SI", "UI", "AnyI", "AnyInteger", "AnySignlessInteger", "AnySignedInteger",
    "AnyUnsignedInteger", "Index", "AnySignlessIntegerOrIndex", "AnyFloat", "F", "F16", "F32", "F64", "F80", "F128", "BF16", "TF32", "F8E4M3FN", "F8E5M2", "F8E4M3FNUZ", "F8E5M2FNUZ", "F8E8M0FNU", "F6E2M3FN", "F6E3M2FN", "F4E2M1FN", "AnyComplex", "Complex",
    "BoolLike", "FloatLike", "SignlessIntegerOrIndexLike", "NonZeroSignlessIntegerOrIndexLike", "SignlessFixedWidthIntegerLike", "IndexCastLike", "BitcastLike",
    "VectorOfNonZeroRankOf", "VectorOfAnyRankOf", "FixedVectorOfAnyRank", "VectorOfLengthAndType", "FixedVectorOfLengthAndType", "VectorOfRankAndType",
    "AnyVectorOfNonZeroRank", "AnyVectorOfAnyRank", "TensorOf", "RankedTensorOf", "AnyTensor", "AnyRankedTensor", "AnySparseTensor", "MemRefOf", "AnyMemRef",
    "LLVM_Type", "LLVM_AnyFloat", "LLVM_AnyPointer", "LLVM_PointerInAddressSpace", "LLVM_AnyStruct", "LLVM_AnyAggregate", "LLVM_AnyVector", "LLVM_VectorOf",
    "LLVM_ScalarOrVectorOf", "TransformHandleTypeInterface", "TransformParamTypeInterface", "TransformValueHandleTypeInterface",
];

/// 公共属性约束词汇（`mlirformat` 导出的、实现 `AttrConstraint` 的类型，名字同 ODS）；用法同上，项的字段是属性时生成属性约束的检查
const ATTR_CONSTRAINTS: [&str; 66] = [
    "AnyAttr", "SymbolRefAttr", "FlatSymbolRefAttr", "DictionaryAttr", "AffineMapAttr", "TypedArrayAttr", "StrArrayAttr", "TypeArrayAttr", "SymbolRefArrayAttr", "FlatSymbolRefArrayAttr", "BoolArrayAttr", "AffineMapArrayAttr", "DictArrayAttr", "IndexListArrayAttr",
    "AnyAttrOf", "ArrayAttr", "ArrayCount", "ArrayMaxCount", "ArrayMinCount", "BoolAttr", "ConfinedAttr", "DenseArrayCount", "DenseArrayMaxCt", "DenseArrayMinCt",
    "DenseArrayNonNegative", "DenseArraySorted", "DenseArrayStrictlyPositive", "DenseArrayStrictlySorted", "DenseBoolArrayAttr", "DenseI8ArrayAttr", "DenseI16ArrayAttr",
    "DenseI32ArrayAttr", "DenseI64ArrayAttr", "DenseIntArrayAttr", "F16Attr", "F32Attr", "F64Attr", "FloatAttr", "I1Attr", "I8Attr", "I16Attr", "I32ArrayAttr", "I32Attr",
    "I64ArrayAttr", "I64Attr", "IndexAttr", "IntArrayAttr", "IntAttr", "IntIsOneOf", "IntMaxValue", "IntMinValue", "IntNEQValue", "IntNonNegative", "IntPositive",
    "IntPositivePowerOf2", "IntPowerOf2", "SI32Attr", "SI64Attr", "SIntAttr", "StrAttr", "TypeAttr", "TypeAttrOf", "UI32Attr", "UI64Attr", "UIntAttr", "UnitAttr",
];

/// 多字段类型关系的项与 `mlirformat::TypeMatch` 的变体
const TYPE_MATCHES: [(&str, &str); 4] = [("AllTypesMatch", "Type"), ("AllElementTypesMatch", "ElementType"), ("AllShapesMatch", "Shape"), ("AllRanksMatch", "Rank")];

/// 查父 op 的项（参数是 op 类型，不是字段）
const PARENTS: [&str; 2] = ["HasParent", "ParentOneOf"];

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

/// `traits(..)` / `verify(..)` 里的一项：名字，`<..>` 参数，带字段时是字段
pub type Item = (Ident, Option<AngleBracketedGenericArguments>, Option<Vec<Ident>>);

/// 是类型约束项：带 `<..>`（`TypesMatchWith` 除外），或是词汇表里的名字（trait 位除外）
fn is_type(c: &Ident, g: Option<&AngleBracketedGenericArguments>) -> bool {
    if c == "TypesMatchWith" {
        return false;
    }
    g.is_some() || TYPE_CONSTRAINTS.iter().any(|t| c == t) || ATTR_CONSTRAINTS.iter().any(|t| c == t)
}

/// 类型约束项写成的类型（`名字` 或 `名字<..>`）
fn constraint_ty(c: &Ident, g: Option<&AngleBracketedGenericArguments>) -> TokenStream {
    quote!(#c #g)
}

/// `ts` 里出现的词汇名（去重）
fn vocab_in(ts: TokenStream, out: &mut Vec<Ident>) {
    for t in ts {
        match t {
            TokenTree::Ident(i) if TYPE_CONSTRAINTS.iter().chain(&ATTR_CONSTRAINTS).any(|n| i == n) && !out.contains(&i) => out.push(i),
            TokenTree::Group(g) => vocab_in(g.stream(), out),
            _ => {}
        }
    }
}

/// 校验函数体；`items` 是 `traits(..)` 里的项、`context` 是 `verify(..)` 里的，都按写的次序，先 `items` 后 `context`；`segs`：有没有
/// operand / 结果分段属性（有就查各段之和）。
/// 没有约束项时为 `None`（不生成 `__ir_verify`，`IRVerify::VERIFY` 取缺省的 `None`）
pub fn body(s: &Schema, items: &[Item], context: &[Item], segs: [bool; 2]) -> syn::Result<Option<TokenStream>> {
    let root = &s.root;
    let operands: Vec<&Field> = s.fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).collect();
    let results: Vec<&Field> = s.fields.iter().filter(|f| matches!(f.role, Role::Result { .. }) && !f.reg).collect();
    let constraint_items: Vec<(&Ident, Option<&AngleBracketedGenericArguments>, &Vec<Ident>)> =
        items.iter().filter_map(|(c, g, f)| Some((c, g.as_ref(), f.as_ref()?))).filter(|(c, g, _)| is_type(c, *g)).collect();
    // 字段都是属性的是属性约束，其余是类型约束
    let is_prop = |id: &Ident| s.by_ident(id).is_some_and(|f| matches!(f.role, Role::Prop { .. }));
    let (attr_items, type_items): (Vec<_>, Vec<_>) = constraint_items.into_iter().partition(|(_, _, fs)| !fs.is_empty() && fs.iter().all(is_prop));
    for (c, _, fields) in &type_items {
        for id in *fields {
            if !operands.iter().chain(&results).any(|f| f.ident == *id) {
                return Err(Error::new(id.span(), format!("{c}: `{id}` 不是 operand 或（非寄存器的）结果字段")));
            }
        }
    }
    let mut stmts = Vec::new();
    // 用到的词汇名从 mlirformat 引入
    let mut vocab = Vec::new();
    for (c, g, _) in items.iter().filter(|(c, g, f)| f.is_some() && is_type(c, g.as_ref())) {
        vocab_in(constraint_ty(c, g.as_ref()), &mut vocab);
    }
    for (c, g, _) in items.iter().filter(|(c, _, _)| c == "TypesMatchWith") {
        vocab_in(quote!(#c #g), &mut vocab);
    }
    if !vocab.is_empty() {
        stmts.push(quote!(#[allow(unused_imports)] use #root::{#(#vocab),*};));
    }
    // 同 ODS：先查属性（按写的次序），报错用 ODS 里的名字
    for (c, g, fields) in &attr_items {
        let ty = constraint_ty(c, *g);
        for id in *fields {
            let name = s.by_ident(id).map_or_else(|| id.to_string(), |f| f.name.clone());
            stmts.push(quote!(<#ty as #root::AttrConstraint>::check(ssa.cfg().interners(), #name, &self.#id)?;));
        }
    }
    // 再按次序查全部操作数、再查全部结果的类型，下标按平铺的位置数
    for (what, fields) in [("operand", &operands), ("result", &results)] {
        let mut each = Vec::new();
        for f in fields.iter() {
            let id = &f.ident;
            let cs: Vec<TokenStream> = type_items.iter().filter(|(_, _, fs)| fs.contains(id)).map(|(c, g, _)| constraint_ty(c, *g)).collect();
            let variadic = f.arity == Arity::Variadic;
            let operand = what == "operand";
            let checks = |t: TokenStream| quote!(#(<#cs as #root::TypeConstraint>::check(ssa.cfg().interners(), #what, __i, #variadic, #t)?;)*);
            each.push(match f.arity {
                Arity::One => {
                    let c = checks(if operand { quote!(ssa.value(self.#id).ty()) } else { quote!(self.#id) });
                    quote!({ #c __i += 1; })
                }
                Arity::Optional => {
                    let c = checks(if operand { quote!(ssa.value(*__x).ty()) } else { quote!(*__x) });
                    quote!(if let ::core::option::Option::Some(__x) = &self.#id { #c __i += 1; })
                }
                Arity::Variadic => {
                    let c = checks(if operand { quote!(ssa.value(*__x).ty()) } else { quote!(*__x) });
                    quote!(for __x in &self.#id { #c __i += 1; })
                }
            });
        }
        if fields.iter().any(|f| type_items.iter().any(|(_, _, fs)| fs.contains(&f.ident))) {
            stmts.push(quote!({ let mut __i = 0usize; #(#each)* let _ = __i; }));
        }
    }
    for (has, name) in segs.into_iter().zip(["AttrSizedOperandSegments", "AttrSizedResultSegments"]) {
        if has {
            let c = format_ident!("{name}");
            stmts.push(quote!(<#root::#c as #root::ContextConstraint<()>>::check(ctx, ssa, op, ())?;));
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
        Some(quote!(self.#i))
    };
    // trait 位的检查要全部操作数、结果的类型，用到时建一次
    let mut types_built = false;
    for (c, g, args) in items {
        match args {
            Some(_) if is_type(c, g.as_ref()) => {}
            Some(m) if TYPE_MATCHES.iter().any(|(t, _)| c == t) => {
                let variant = format_ident!("{}", TYPE_MATCHES.iter().find(|(t, _)| c == t).map_or("Type", |(_, v)| *v));
                let names = m.iter().map(|x| s.by_ident(x).map_or_else(|| x.to_string(), |f| f.name.clone())).collect::<Vec<_>>().join(", ");
                let Some(tys) = m.iter().map(one_ty).collect::<Option<Vec<_>>>() else { continue };
                stmts.push(quote!(#root::TypeMatch::#variant.check(ssa.cfg().interners(), #names, &[#(#tys),*])?;));
            }
            Some(m) if c == "TypesMatchWith" => {
                let Some(g) = g else { return Err(Error::new(c.span(), "TypesMatchWith<X>(from, to)：X 实现 mlirformat::TypesMatchWith")) };
                let x = &g.args;
                let [from, to] = &m[..] else { return Err(Error::new(c.span(), "TypesMatchWith<X>(from, to) 要两个字段")) };
                let (Some(from), Some(to)) = (one_ty(from), one_ty(to)) else { continue };
                stmts.push(quote!(<#x as #root::TypesMatchWith>::check(ssa.cfg().interners(), #from, #to)?;));
            }
            Some(_) if PARENTS.iter().any(|t| c == t) => return Err(Error::new(c.span(), format!("{c} 要看父 op，写在 `verify(..)` 里"))),
            // 访存事实（见 `mem_access.rs`），不是约束
            Some(_) if super::mem_access::NAMES.iter().any(|n| c == n) => {}
            Some(fields) => {
                // 拿不到 `ssa`：operand、存句柄的结果换成类型传进去，其余传字段本身
                let args = fields.iter().map(|id| static_arg(s, c, id)).collect::<syn::Result<Vec<_>>>()?;
                // 没列字段：检查整个结构体
                let args = if args.is_empty() { quote!(self) } else { quote!((#(#args,)*)) };
                stmts.push(quote!(<#c as #root::Constraint<_>>::check(ssa.cfg().interners(), #args).map_err(::core::convert::Into::<#root::VerifyMsg>::into)?;));
            }
            None if c == "SingleBlock" || c == "NoRegionArguments" => {
                let no_terminator = items.iter().any(|(t, _, a)| a.is_none() && t == "NoTerminator");
                stmts.push(regions(s, &c.to_string(), no_terminator));
            }
            None => {
                let Some((_, m)) = TRAIT_CHECKS.iter().find(|(t, _)| c == t) else { continue };
                if !types_built {
                    stmts.push(op_types(root, &operands, &results));
                    types_built = true;
                }
                let m = format_ident!("{m}");
                stmts.push(quote!(__types.#m()?;));
            }
        }
    }
    for (c, g, fields) in context {
        let Some(fields) = fields else { return Err(Error::new(c.span(), "`verify(..)` 里的项要写字段：`名字(字段, ..)`")) };
        if is_type(c, g.as_ref()) || TYPE_MATCHES.iter().any(|(t, _)| c == t) || c == "TypesMatchWith" {
            return Err(Error::new(c.span(), format!("{c} 是类型 / 属性约束，写在 `traits(..)` 里")));
        }
        if PARENTS.iter().any(|t| c == t) {
            stmts.push(has_parent(root, fields));
            continue;
        }
        let args = fields
            .iter()
            .map(|id| match field_of(s, c, id)? {
                // 单个的存句柄结果字段直接给句柄；可选 / 变长的原样（`&Option<Ty>` / `&Vec<Ty>`）
                f if f.handle && f.arity == Arity::One => Ok(quote!(self.#id)),
                f if is_type_prop(f) => Ok(quote!(self.#id)),
                _ => Ok(quote!(&self.#id)),
            })
            .collect::<syn::Result<Vec<_>>>()?;
        stmts.push(quote!(<#c as #root::ContextConstraint<_>>::check(ctx, ssa, op, (#(#args,)*)).map_err(::core::convert::Into::<#root::VerifyMsg>::into)?;));
    }
    if stmts.is_empty() {
        return Ok(None);
    }
    Ok(Some(quote! {
        #(#stmts)*
        ::core::result::Result::Ok(())
    }))
}

fn field_of<'s>(s: &'s Schema, c: &Ident, id: &Ident) -> syn::Result<&'s Field> {
    s.by_ident(id).ok_or_else(|| Error::new(id.span(), format!("{c}: 没有字段 `{id}`")))
}

/// 类型属性（字段存句柄 `Ty`）
fn is_type_prop(f: &Field) -> bool {
    matches!(f.role, Role::Prop { .. }) && super::last_segment(&f.ty).as_deref() == Some("Ty")
}

/// 字段 `id` 作 `traits(..)` 里约束的参数：operand 与存句柄的结果给类型（`Ty`、`Option<Ty>`、`&[Ty]`），其余给字段的引用
fn static_arg(s: &Schema, c: &Ident, id: &Ident) -> syn::Result<TokenStream> {
    let f = field_of(s, c, id)?;
    let ty = |x: TokenStream| match f.role {
        Role::Operand { .. } => quote!(ssa.value(#x).ty()),
        _ => x,
    };
    if !matches!(f.role, Role::Operand { .. }) && !f.handle {
        if is_type_prop(f) {
            return Ok(quote!(self.#id));
        }
        return Ok(quote!(&self.#id));
    }
    Ok(match f.arity {
        Arity::One => ty(quote!(self.#id)),
        Arity::Optional => {
            let t = ty(quote!(__x));
            quote!(self.#id.map(|__x| #t))
        }
        Arity::Variadic => {
            let t = ty(quote!(__x));
            quote!(&self.#id.iter().map(|&__x| #t).collect::<::std::vec::Vec<_>>()[..])
        }
    })
}

/// `ir_props` 的函数体：先逐个 property 转成字段类型（上游 property 转换），再查各属性约束项的存储类（`AttrConstraint::check_kind`），按写的次序。
/// 没有 property 也没有属性约束项时为 `None`（不生成 `__ir_props`，`IRVerify::PROPS` 取缺省的 `None`）
pub fn props(s: &Schema, items: &[Item]) -> Option<TokenStream> {
    let root = &s.root;
    let is_prop = |id: &Ident| s.by_ident(id).is_some_and(|f| matches!(f.role, Role::Prop { .. }));
    let mut vocab = Vec::new();
    let mut stmts = Vec::new();
    for (c, g, fields) in items.iter().filter_map(|(c, g, f)| Some((c, g.as_ref(), f.as_ref()?))) {
        if !is_type(c, g) || fields.is_empty() || !fields.iter().all(is_prop) {
            continue;
        }
        let ty = constraint_ty(c, g);
        vocab_in(ty.clone(), &mut vocab);
        for id in fields {
            let name = s.by_ident(id).map_or_else(|| id.to_string(), |f| f.name.clone());
            stmts.push(quote!(<#ty as #root::AttrConstraint>::check_kind(itn, #name, &__t.#id)?;));
        }
    }
    let uses = if vocab.is_empty() { quote!() } else { quote!(#[allow(unused_imports)] use #root::{#(#vocab),*};) };
    // 各 property 先转成字段的类型（上游 setPropertiesFromAttr）：只看 `<{..}>` 里写了的
    let convs: Vec<TokenStream> = s.props().enumerate().map(|(k, f)| {
        let (ty, sp) = (&f.ty, super::spec(root, f));
        let Role::Prop { name, .. } = &f.role else { unreachable!() };
        quote! {
            if let ::core::option::Option::Some(__a) = op.prop_at(#k).filter(|a| *a != #root::Attr::UNIT) {
                if <#ty as #root::PropValue>::from_attr(itn, ::core::option::Option::Some(__a), &#sp).is_err() {
                    return ::core::result::Result::Err(::std::format!("Invalid attribute `{}` in property conversion: {}", #name, #root::Printer::attr_text(itn, __a)));
                }
            }
        }
    }).collect();
    if convs.is_empty() && stmts.is_empty() {
        return None;
    }
    let kinds = if stmts.is_empty() {
        quote!()
    } else {
        quote! {
            let ::core::option::Option::Some(__t) = <Self as #root::Op>::from_op(op, itn) else {
                return ::core::result::Result::Ok(());
            };
            #(#stmts)*
        }
    };
    Some(quote! {
        #uses
        #(#convs)*
        #kinds
        ::core::result::Result::Ok(())
    })
}

/// `HasParent(A, B, ..)`：父 op 是这几种 op 之一（参数是 op 类型，不是字段）；报错同上游
fn has_parent(root: &TokenStream, ops: &[Ident]) -> TokenStream {
    let name = |t: &Ident| quote!(::std::format!("{}.{}", <#t as #root::Op>::DIALECT, <#t as #root::Op>::NAME));
    let msg = if let [one] = ops {
        let n = name(one);
        quote!(::std::format!("expects parent op '{}'", #n))
    } else {
        let names = ops.iter().map(name);
        quote!(::std::format!("expects parent op to be one of '{}'", [#(#names),*].join(", ")))
    };
    quote! {
        if !ssa.op(op).parent_op().is_some_and(|__p| #(ssa.op(__p).is::<#ops>())||*) {
            return ::core::result::Result::Err(#root::VerifyMsg::from(#msg));
        }
    }
}

/// 对每个 region（按字段次序编号）的检查：`SingleBlock` 至多一个块、块非空（`NoTerminator` 时可空），
/// `NoRegionArguments` 入口块没有参数；报错同上游
fn regions(s: &Schema, trait_: &str, no_terminator: bool) -> TokenStream {
    let root = &s.root;
    let check = match trait_ {
        "SingleBlock" => {
            let empty = if no_terminator {
                quote!()
            } else {
                quote! {
                    if __blocks.first().is_some_and(|b| ssa.block(*b).first_op().is_none()) {
                        return ::core::result::Result::Err(#root::VerifyMsg::from("expects a non-empty block"));
                    }
                }
            };
            quote! {
                let __blocks = ssa.region(__r).blocks();
                if __blocks.len() > 1 {
                    return ::core::result::Result::Err(#root::VerifyMsg::from(::std::format!("expects region #{} to have 0 or 1 blocks", __k)));
                }
                #empty
            }
        }
        _ => quote! {
            if ssa.region(__r).blocks().first().is_some_and(|b| !ssa.block(*b).args().is_empty()) {
                return ::core::result::Result::Err(#root::VerifyMsg::from(::std::format!("region #{} should have no arguments", __k)));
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
fn op_types(root: &TokenStream, operands: &[&Field], results: &[&Field]) -> TokenStream {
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
            Arity::One => {
                quote!(__types.results.push(self.#i);)
            }
            Arity::Optional => quote!(if let ::core::option::Option::Some(__t) = self.#i { __types.results.push(__t); }),
            Arity::Variadic => quote!(for &__t in &self.#i { __types.results.push(__t); }),
        }
    });
    quote! {
        let mut __types = #root::OpTypes { itn: ssa.cfg().interners(), operands: ::std::vec::Vec::new(), results: ::std::vec::Vec::new() };
        #(#push_operand)*
        #(#push_result)*
    }
}
