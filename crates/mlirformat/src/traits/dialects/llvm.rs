//! llvm 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `LLVMOpBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Attr, AttrData, AttrTrait, Dim, FloatKind, Context, ShapedKind, Ty, TypeData, TypeTrait};

use crate::{Cases, Const, Constraint, LLVM_AnyAggregate, LLVM_AnyFloat, LLVM_Type, Printer, TypeConstraint, VerifyMsg, Linkage};
use crate::dialects::llvm::{AtomicOrdering, LlvmArray, LlvmByte, LlvmFunc, LlvmLabel, LlvmMetadata, LlvmPtr, LlvmStruct, LlvmTarget, LlvmVoid, ZeroAttr};
use crate::shaped::Shaped;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct LlvmTy;

impl LlvmTy {
    /// 字符串内容里代表一个不合法 UTF-8 字节的字符
    pub(crate) fn is_raw_byte(c: char) -> bool {
        ('\u{10FF00}'..='\u{10FFFF}').contains(&c)
    }

    /// 上游 `extractVectorElementType`
    pub(crate) fn elem_of(ctx: &Context, ty: Ty) -> Ty {
        LlvmTy::vector_of(ctx, ty).map_or(ty, |(_, e)| e)
    }

    /// 一维 vector 的（元素个数，元素类型）；不是 vector 为 `None`
    pub(crate) fn vector_of(ctx: &Context, ty: Ty) -> Option<(i64, Ty)> {
        let s = Shaped::vector(ty, ctx)?;
        let n = s.shape?.first().map(Shaped::dim_len)?;
        Some((n, s.elem))
    }

    pub(crate) fn int_width(ctx: &Context, ty: Ty) -> Option<u32> {
        match ctx.ty_data(ty) {
            TypeData::Integer { width, .. } => Some(*width),
            _ => None,
        }
    }
}

/// `Token`（CommonTypeConstraints.td）：`!llvm.token` / builtin token
pub struct Token;

impl TypeConstraint for Token {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        *ctx.ty_data(ty) == TypeData::Token
    }

    fn summary() -> String {
        String::from("token")
    }
}

/// `LLVM_MetadataType`
pub struct LLVM_MetadataType;

impl TypeConstraint for LLVM_MetadataType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        LlvmMetadata::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("LLVM metadata type")
    }
}

/// `LLVM_AnyNonAggregate`：LLVM 兼容、不是结构体 / 数组
pub struct LLVM_AnyNonAggregate;

impl TypeConstraint for LLVM_AnyNonAggregate {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        LLVM_Type::holds(ctx, ty) && !LLVM_AnyAggregate::holds(ctx, ty)
    }

    fn summary() -> String {
        String::from("LLVM-compatible non-aggregate type")
    }
}

/// `!llvm.ptr` 的地址空间；不是指针为 `None`
fn ptr_space(ctx: &Context, ty: Ty) -> Option<u32> {
    LlvmPtr::of(ty, ctx).map(|p| p.space)
}

/// `LLVM_LoadableType`（上游 `isLoadableType`）：有大小的 LLVM 类型——不是 void、函数、不透明结构体
pub struct LLVM_LoadableType;

impl TypeConstraint for LLVM_LoadableType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        if !LLVM_Type::holds(ctx, ty) || *ctx.ty_data(ty) == TypeData::Token {
            return false;
        }
        if let Some(s) = LlvmStruct::of(ty, ctx) {
            return !s.opaque;
        }
        // target 扩展类型只有支持访存的（`supportsMemOps`：spirv.*、aarch64.svcount）才可读写
        if let Some(t) = LlvmTarget::of(ty, ctx) {
            return t.name.starts_with("spirv.") || t.name == "aarch64.svcount";
        }
        LlvmVoid::of(ty, ctx).is_none() && LlvmFunc::of(ty, ctx).is_none() && LlvmLabel::of(ty, ctx).is_none() && LlvmMetadata::of(ty, ctx).is_none()
    }

    fn summary() -> String {
        String::from("LLVM type with size")
    }
}

/// `llvm.zext` / `llvm.sext`（上游 `verifyExtOp`）
pub struct ExtOp;

impl Constraint<(Ty, Ty)> for ExtOp {
    fn check(ctx: &Context, (arg, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let a = arg;
        let (iw, ow) = match (LlvmTy::vector_of(ctx, a), LlvmTy::vector_of(ctx, res)) {
            (Some((n, ie)), Some((m, oe))) => {
                if n != m {
                    return Err(VerifyMsg::plain("input and output vectors are of incompatible shape"));
                }
                (LlvmTy::int_width(ctx, ie), LlvmTy::int_width(ctx, oe))
            }
            (Some(_), None) => return Err(VerifyMsg::plain("input type is a vector but output type is an integer")),
            (None, Some(_)) => return Err(VerifyMsg::plain("input type is an integer but output type is a vector")),
            (None, None) => (LlvmTy::int_width(ctx, a), LlvmTy::int_width(ctx, res)),
        };
        match (iw, ow) {
            (Some(i), Some(o)) if o <= i => Err(VerifyMsg::plain("integer width of the output type is smaller or equal to the integer width of the input type")),
            _ => Ok(()),
        }
    }
}

/// `llvm.bitcast`
pub struct Bitcast;

impl Constraint<(Ty, Ty)> for Bitcast {
    fn check(ctx: &Context, (arg, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let a = arg;
        let (se, de) = (LlvmTy::elem_of(ctx, a), LlvmTy::elem_of(ctx, res));
        let byte = |t: Ty| LlvmByte::of(t, ctx).is_some();
        if byte(se) || byte(de) {
            return Ok(());
        }
        let (src, dst) = (ptr_space(ctx, se), ptr_space(ctx, de));
        match (src, dst) {
            (None, None) => Ok(()),
            (Some(s), Some(d)) => {
                if LlvmTy::vector_of(ctx, res).is_some() && LlvmTy::vector_of(ctx, a).is_none() {
                    Err(String::from("cannot cast pointer to vector of pointers").into())
                } else if LlvmTy::vector_of(ctx, res).is_none() && LlvmTy::vector_of(ctx, a).is_some() {
                    Err(String::from("cannot cast vector of pointers to pointer").into())
                } else if s != d {
                    Err(String::from("cannot cast pointers of different address spaces, use 'llvm.addrspacecast' instead").into())
                } else {
                    Ok(())
                }
            }
            _ => Err(String::from("can only cast pointers from and to pointers").into()),
        }
    }
}

/// `llvm.intr.sincos`：结果是两个元素都等于操作数类型的结构体
pub struct Sincos;

impl Constraint<(Ty, Ty)> for Sincos {
    fn check(ctx: &Context, (val, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let t = val;
        let fields = LlvmStruct::of(res, ctx).and_then(|_| Some([LlvmTy::element_type(ctx, res, &[0])?, LlvmTy::element_type(ctx, res, &[1])?]));
        let two = LlvmTy::element_type(ctx, res, &[2]).is_none();
        match fields {
            Some([a, b]) if two && a == t && b == t => Ok(()),
            _ => Err(format!("expected result type to be an homogeneous struct with two elements matching the operand type, but got '{res}'", res = Printer::type_text(ctx, res)).into()),
        }
    }
}

/// 期望的指针向量类型：`ptrs` 的元素类型、`n` 个
fn ptrs_like(ctx: &Context, ptrs: Ty, n: i64) -> Ty {
    ctx.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(n)])), elem: LlvmTy::elem_of(ctx, ptrs), extras: Box::default() })
}

/// `llvm.intr.masked.gather`：指针向量与结果向量个数相同
pub struct MaskedGather;

impl Constraint<(Ty, Ty)> for MaskedGather {
    fn check(ctx: &Context, (ptrs, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = LlvmTy::vector_of(ctx, res) else { return Ok(()) };
        let want = ptrs_like(ctx, p, n);
        if p != want { Err(format!("expected operand #1 type to be '{want}'", want = Printer::type_text(ctx, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.intr.masked.scatter`：指针向量与值向量个数相同
pub struct MaskedScatter;

impl Constraint<(Ty, Ty)> for MaskedScatter {
    fn check(ctx: &Context, (value, ptrs): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = LlvmTy::vector_of(ctx, value) else { return Ok(()) };
        let want = ptrs_like(ctx, p, n);
        if p != want { Err(format!("expected operand #2 type to be '{want}'", want = Printer::type_text(ctx, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.fence`：只能是 acquire / release / acq_rel / seq_cst
pub struct LlvmFence;

impl Constraint<(&AtomicOrdering,)> for LlvmFence {
    fn check(_: &Context, (o,): (&AtomicOrdering,)) -> Result<(), crate::VerifyMsg> {
        if matches!(o, AtomicOrdering::NotAtomic | AtomicOrdering::Unordered | AtomicOrdering::Monotonic) {
            Err(String::from("can be given only acquire, release, acq_rel, and seq_cst orderings").into())
        } else {
            Ok(())
        }
    }
}

/// 上游 `isTypeCompatibleWithAtomicOp`（缺省数据布局）：整数 / 指针 / LLVM 浮点，位宽至少 8 且是 2 的幂
fn atomic_ok(ctx: &Context, ty: Ty) -> bool {
    let bits = match ctx.ty_data(ty) {
        TypeData::Integer { width, .. } => *width,
        TypeData::Float(k) if LLVM_AnyFloat::holds(ctx, ty) => k.bits(),
        _ if ptr_space(ctx, ty).is_some() => 64,
        _ => return false,
    };
    bits >= 8 && bits.is_power_of_two()
}

/// 上游 `verifyAtomicMemOp`
fn atomic_mem(ctx: &Context, ty: Ty, ordering: Option<AtomicOrdering>, alignment: Option<Attr>, syncscope: Option<Attr>, bad: [AtomicOrdering; 2]) -> Result<(), crate::VerifyMsg> {
    match ordering {
        Some(o) if o != AtomicOrdering::NotAtomic => {
            if !atomic_ok(ctx, ty) {
                return Err(format!("unsupported type '{ty}' for atomic access", ty = Printer::type_text(ctx, ty)).into());
            }
            if bad.contains(&o) {
                return Err(format!("unsupported ordering '{}'", o.word()).into());
            }
            if alignment.is_none() {
                return Err(String::from("expected alignment for atomic access").into());
            }
            Ok(())
        }
        _ if syncscope.is_some() => Err(String::from("expected syncscope to be null for non-atomic access").into()),
        _ => Ok(()),
    }
}

/// `llvm.load` 的原子访问
pub struct AtomicLoad;

impl Constraint<(Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)> for AtomicLoad {
    fn check(ctx: &Context, (res, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(ctx, res, *o, *align, *scope, [AtomicOrdering::Release, AtomicOrdering::AcqRel])
    }
}

/// `llvm.store` 的原子访问
pub struct AtomicStore;

impl Constraint<(Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)> for AtomicStore {
    fn check(ctx: &Context, (value, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(ctx, value, *o, *align, *scope, [AtomicOrdering::Acquire, AtomicOrdering::AcqRel])
    }
}

/// `llvm.extractvalue`：按 `position` 取下去的类型与结果一致
pub struct ExtractValue;

impl Constraint<(Ty, &Attr, Ty)> for ExtractValue {
    fn check(ctx: &Context, (container, position, res): (Ty, &Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let c = container;
        let mut t = c;
        for idx in Const::ints_of(ctx, *position).unwrap_or_default() {
            let aggregate = LLVM_AnyAggregate::holds(ctx, t);
            t = match LlvmTy::element_type(ctx, t, &[idx]) {
                Some(x) => x,
                None if aggregate => return Err(format!("position out of bounds: {idx}").into()),
                None => return Err(format!("expected LLVM IR structure/array type, got: '{}'", Printer::type_text(ctx, t)).into()),
            };
        }
        if t != res {
            return Err(format!("Type mismatch: extracting from '{c}' should produce '{t}' but this op returns '{res}'", c = Printer::type_text(ctx, c), res = Printer::type_text(ctx, res), t = Printer::type_text(ctx, t)).into());
        }
        Ok(())
    }
}

/// `llvm.getelementptr`：动态下标个数、`inbounds_flag`、结构体下标是常量且不越界
pub struct Gep;

const DYNAMIC_INDEX: i64 = i32::MIN as i64;

impl Constraint<(&[Ty], &Attr, &Attr, &Option<Attr>)> for Gep {
    fn check(ctx: &Context, (dynamic, raw, elem, flags): (&[Ty], &Attr, &Attr, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let raw = Const::ints_of(ctx, *raw).unwrap_or_default();
        if raw.iter().filter(|&&k| k == DYNAMIC_INDEX).count() != dynamic.len() {
            return Err(String::from("expected as many dynamic indices as specified in 'rawConstantIndices'").into());
        }
        if flags.and_then(|a| ctx.attr_data(a).as_i64()) == Some(1) {
            return Err(String::from("'inbounds_flag' cannot be used directly.").into());
        }
        let AttrData::Type(elem) = ctx.attr_data(*elem) else { return Ok(()) };
        let mut t = *elem;
        for (pos, &k) in raw.iter().enumerate().skip(1) {
            t = match ctx.ty_data(t) {
                _ if LlvmStruct::of(t, ctx).is_some() => {
                    if k == DYNAMIC_INDEX {
                        return Err(format!("expected index {pos} indexing a struct to be constant").into());
                    }
                    LlvmTy::element_type(ctx, t, &[k]).ok_or_else(|| format!("index {pos} indexing a struct is out of bounds"))?
                }
                _ if LlvmArray::of(t, ctx).is_some() => LlvmTy::element_type(ctx, t, &[0]).ok_or_else(|| format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(ctx, t)))?,
                _ => match LlvmTy::vector_of(ctx, t) {
                    Some((_, e)) => e,
                    None => return Err(format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(ctx, t)).into()),
                },
            };
        }
        Ok(())
    }
}

/// 上游 `verifyOperandBundles`：标签都是字符串、个数等于操作数组数
pub struct OperandBundles;

impl Constraint<(&Attr, &Option<Attr>)> for OperandBundles {
    fn check(ctx: &Context, (sizes, tags): (&Attr, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let n = Const::ints_of(ctx, *sizes).map_or(0, |v| v.len());
        let tags = tags.and_then(|a| Const::array_of(ctx, a)).unwrap_or(&[]);
        if tags.iter().any(|&t| Const::str_of(ctx, t).is_none()) {
            return Err(VerifyMsg::plain("operand bundle tag must be a StringAttr"));
        }
        if n != tags.len() {
            return Err(VerifyMsg::plain(format!("expected {n} operand bundle tags, but actually got {}", tags.len())));
        }
        Ok(())
    }
}

/// `checkGlobalXtorData` 与三组个数相同
fn xtors(ctx: &Context, what: &str, fns: Attr, priorities: Attr, data: Attr) -> Result<(), crate::VerifyMsg> {
    let items = |a: Attr| Const::array_of(ctx, a).map_or(0, <[Attr]>::len);
    if let Some(xs) = Const::array_of(ctx, data) {
        if !xs.iter().all(|&v| matches!(ctx.attr_data(v), AttrData::SymbolRef(p) if p.len() == 1) || ZeroAttr::of(v, ctx).is_some()) {
            return Err(VerifyMsg::plain("data element must be symbol or #llvm.zero"));
        }
    }
    if items(fns) == items(priorities) && items(fns) == items(data) {
        Ok(())
    } else {
        Err(VerifyMsg::plain(format!("{what}, priorities, and data must have the same number of elements")))
    }
}

/// `llvm.mlir.global_ctors`
pub struct GlobalCtors;

impl Constraint<(&Attr, &Attr, &Attr)> for GlobalCtors {
    fn check(ctx: &Context, (c, p, d): (&Attr, &Attr, &Attr)) -> Result<(), crate::VerifyMsg> {
        xtors(ctx, "ctors", *c, *p, *d)
    }
}

/// `llvm.mlir.global_dtors`
pub struct GlobalDtors;

impl Constraint<(&Attr, &Attr, &Attr)> for GlobalDtors {
    fn check(ctx: &Context, (c, p, d): (&Attr, &Attr, &Attr)) -> Result<(), crate::VerifyMsg> {
        xtors(ctx, "dtors", *c, *p, *d)
    }
}

/// `llvm.mlir.ifunc`：只支持部分链接方式
pub struct IFuncLinkage;

impl Constraint<(&Linkage,)> for IFuncLinkage {
    fn check(_: &Context, (linkage,): (&Linkage,)) -> Result<(), crate::VerifyMsg> {
        use crate::Linkage::{External, Internal, Linkonce, LinkonceOdr, Private, Weak, WeakOdr};
        let l = linkage.word();
        if matches!(linkage, External | Internal | Private | Weak | WeakOdr | Linkonce | LinkonceOdr) {
            Ok(())
        } else {
            Err(format!("'{l}' linkage not supported in ifuncs, available options: private, internal, linkonce, weak, linkonce_odr, weak_odr, or external linkage").into())
        }
    }
}

/// `llvm.mlir.constant`（上游 `ConstantOp::verify` 的结构部分：字符串、结构体、target 扩展类型、属性种类与结果类型的搭配）
pub struct Constant;

impl Constraint<(&Attr, Ty)> for Constant {
    fn check(ctx: &Context, (value, ty): (&Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let value = ctx.attr_data(*value);
        let (array, strukt) = (LlvmArray::of(ty, ctx), LlvmStruct::of(ty, ctx));
        if let AttrData::Str { text, .. } = value {
            let text = ctx.sym_str(*text);
            // 含不合法 UTF-8 字节的不核对长度
            let n = if text.contains(LlvmTy::is_raw_byte) { 0 } else { text.len() };
            let ok = array.is_some_and(|a| a.elem == Ty::I8 && a.len == n as u64);
            return if ok { Ok(()) } else { Err(format!("expected array type of {n} i8 elements for the string constant").into()) };
        }
        if let Some(s) = strukt {
                let AttrData::Array(xs) = value else { return Err(String::from("expected array attribute for struct type").into()) };
                let fields = s.fields.unwrap_or_default();
                let count = fields.len();
                if xs.len() != count {
                    return Err(format!("expected array attribute of size {count}").into());
                }
                for (i, (&a, &et)) in xs.iter().zip(&fields).enumerate() {
                    if !matches!(ctx.ty_data(et), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)) {
                        return Err(String::from("expected struct element types to be floating point type or integer type").into());
                    }
                    let own = match ctx.attr_data(a) {
                        d @ (AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Bool(_)) => d.own_type(),
                        _ => return Err(String::from("expected element of array attribute to be floating point or integer").into()),
                    };
                    if own.is_some_and(|t| t != et) {
                        return Err(format!("struct element at index {i} is of wrong type").into());
                    }
                }
                return Ok(());
        }
        if LlvmTarget::of(ty, ctx).is_some() {
            return Err(String::from("does not support target extension type.").into());
        }
        match value {
                AttrData::Builtin { name: n, body, ty: Some(at) } if matches!(ctx.sym_str(*n), "dense" | "sparse" | "dense_resource") => elements_constant(ctx, ctx.sym_str(*n), ctx.sym_str(*body), *at, ty),
                AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Bool(_) => match value.own_type().and_then(|t| ctx.ty_data(t).float()) {
                    Some(k) => float_semantics(ctx, k, ty),
                    None if !matches!(value, AttrData::Float { .. }) && !matches!(ctx.ty_data(ty), TypeData::Integer { .. }) => Err(String::from("expected integer type").into()),
                    None => Ok(()),
                },
                AttrData::Array(_) if array.is_none() => Err(String::from("expected array or struct type for array attribute").into()),
                _ => Ok(()),
        }
    }
}

/// 上游 `verifyFloatSemantics`：浮点属性配浮点类型须同语义，配整数类型须同位宽
fn float_semantics(ctx: &Context, k: FloatKind, ty: Ty) -> Result<(), crate::VerifyMsg> {
    match ctx.ty_data(ty) {
        TypeData::Float(t) if *t != k => Err(String::from("attribute and type have different float semantics").into()),
        TypeData::Integer { width, .. } if *width != k.bits() => Err(format!("expected integer type of width {}", k.bits()).into()),
        _ => Ok(()),
    }
}

/// `llvm.mlir.constant` 的 ElementsAttr（dense / sparse / dense_resource）分支：可伸缩 vector 只收 splat；
/// 其余须是 vector 或 `!llvm.array`，元素个数相同，元素类型搭配同标量
fn elements_constant(ctx: &Context, kind: &str, body: &str, at: Ty, ty: Ty) -> Result<(), crate::VerifyMsg> {
    if Shaped::of(ty, ctx).and_then(|s| s.shape).is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))) {
        let splat = kind == "dense" && !body.trim_start().starts_with('[');
        return if splat { Ok(()) } else { Err(String::from("scalable vector type requires a splat attribute").into()) };
    }
    let is_vector = Shaped::of(ty, ctx).is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector);
    if !is_vector && LlvmArray::of(ty, ctx).is_none() {
        return Err(String::from("expected vector or array type").into());
    }
    // 结果的元素个数与元素类型：vector 直接取；!llvm.array 逐层取第 0 个元素（嵌套数组个数相乘）
    let (count, elem) = if is_vector {
        (Shaped::count_of(ty, ctx), Shaped::elem_of(ty, ctx))
    } else {
        let (mut n, mut t) = (Some(1usize), ty);
        while let Some(a) = LlvmArray::of(t, ctx) {
            n = n.and_then(|n| n.checked_mul(usize::try_from(a.len).ok()?));
            t = a.elem;
        }
        (n, t)
    };
    if let (Some(c), Some(a)) = (count, Shaped::count_of(at, ctx)) {
        if c != a {
            return Err(format!("type and attribute have a different number of elements: {c} vs. {a}").into());
        }
    }
    match ctx.ty_data(Shaped::elem_of(at, ctx)) {
        TypeData::Float(k) => float_semantics(ctx, *k, elem),
        TypeData::Integer { .. } if !matches!(ctx.ty_data(elem), TypeData::Integer { .. }) => Err(String::from("expected integer element type for integer elements attribute").into()),
        _ => Ok(()),
    }
}

/// `llvm.mlir.zero`：target 扩展类型只有 `spirv.*` 能零初始化
pub struct Zero;

impl Constraint<(Ty,)> for Zero {
    fn check(ctx: &Context, (res,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let Some(t) = LlvmTarget::of(res, ctx) else { return Ok(()) };
        if t.name.starts_with("spirv.") { Ok(()) } else { Err(String::from("target extension type does not support zero-initializer").into()) }
    }
}
