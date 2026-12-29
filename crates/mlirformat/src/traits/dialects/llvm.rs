//! llvm 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `LLVMOpBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Attr, AttrData, Dim, FloatKind, Context, ShapedKind, Ty, TypeData};

use crate::{Body, Cases, Const, Constraint, LLVM_AnyAggregate, LLVM_AnyFloat, LLVM_Type, Printer, TypeConstraint, VerifyMsg};
use crate::dialects::llvm::AtomicOrdering;
use crate::shaped::Shaped;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct LlvmTy;

impl LlvmTy {
    /// 按最外层逗号切开（括号、尖括号、方括号、花括号、字符串里的逗号不算）
    pub(crate) fn split_top(s: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let (mut depth, mut start, mut in_str) = (0i32, 0, false);
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            match b[i] {
                b'\\' if in_str => i += 1,
                b'"' => in_str = !in_str,
                b'(' | b'<' | b'[' | b'{' if !in_str => depth += 1,
                b')' | b'>' | b']' | b'}' if !in_str => depth -= 1,
                b',' if !in_str && depth == 0 => {
                    out.push(s[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        if !s[start..].trim().is_empty() {
            out.push(s[start..].trim());
        }
        out
    }

    /// llvm 类型体里的元素类型原文：llvm 方言类型在里面省略 `!llvm.` 前缀（`array<2 x f32>`、`ptr`）
    pub(crate) fn nested_type(ctx: &Context, s: &str) -> Option<Ty> {
        const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
        let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        if LLVM_TYPES.contains(&head) {
            // `array <500 x i32>` 这类类型名和 `<` 之间带空格的写法也收
            return crate::Cursor::parse_type(ctx, &alloc::format!("!llvm.{head}{}", s[head.len()..].trim_start())).ok();
        }
        crate::Cursor::parse_type(ctx, s).ok()
    }

    /// 聚合类型 `ty` 按 `pos` 一层层取下去的元素类型（MLIR 的 `getInsertExtractValueElementType`）；
    /// `ty` 不是 `!llvm.struct` / `!llvm.array` 或下标越界时为 `None`
    pub(crate) fn element_type(ctx: &Context, ty: Ty, pos: &[i64]) -> Option<Ty> {
        let mut t = ty;
        for &i in pos {
            let name = Body::name_ty(ctx, t)?;
            let body = Body::of_ty(ctx, t, name)?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
            let elem = match name {
                "llvm.array" => {
                    let (n, elem) = body.split_once('x')?;
                    if i < 0 || i >= n.trim().parse::<i64>().ok()? {
                        return None;
                    }
                    elem.trim()
                }
                "llvm.struct" => {
                    // 跳过名字 `"name",`，再跳过 `packed`
                    let rest = if body.starts_with('"') { body[1 + body[1..].find('"')? + 1..].trim_start().strip_prefix(',')?.trim_start() } else { body };
                    let rest = rest.strip_prefix("packed").unwrap_or(rest).trim_start();
                    let fields = rest.strip_prefix('(')?.strip_suffix(')')?;
                    *LlvmTy::split_top(fields).get(usize::try_from(i).ok()?)?
                }
                _ => return None,
            };
            t = LlvmTy::nested_type(ctx, elem)?;
        }
        Some(t)
    }

    /// 字符串内容里代表一个不合法 UTF-8 字节的字符
    pub(crate) fn is_raw_byte(c: char) -> bool {
        ('\u{10FF00}'..='\u{10FFFF}').contains(&c)
    }

    /// `#<dialect><word>` 里的 `word`；不是这个方言属性时为 `None`
    pub(crate) fn dialect_word<'s>(ctx: &'s Context, a: Attr, dialect: &str) -> Option<&'s str> {
        Body::of(ctx, a, dialect)?.strip_prefix('<')?.strip_suffix('>').map(str::trim)
    }

    /// 名为 `want` 的方言类型的尖括号正文（含尖括号）
    pub(crate) fn type_body<'t>(ctx: &'t Context, ty: Ty, want: &str) -> Option<&'t str> {
        Body::of_ty(ctx, ty, want).filter(|b| !b.is_empty())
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

/// `!llvm.<名字>` 类型的名字
fn llvm_name(ctx: &Context, ty: Ty) -> Option<&str> {
    Body::name_ty(ctx, ty)?.strip_prefix("llvm.")
}

/// `Token`（CommonTypeConstraints.td）：`!llvm.token` / builtin token
pub struct Token;

impl TypeConstraint for Token {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        *ctx.ty_data(ty) == TypeData::Token || llvm_name(ctx, ty) == Some("token")
    }

    fn summary() -> String {
        String::from("token")
    }
}

/// `LLVM_MetadataType`
pub struct LLVM_MetadataType;

impl TypeConstraint for LLVM_MetadataType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        llvm_name(ctx, ty) == Some("metadata")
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
    crate::dialects::llvm::LlvmPtr::of(ty, ctx).map(|p| p.space)
}

/// `!llvm.target<"name", ..>` 的名字
fn target_ext_name(ctx: &Context, ty: Ty) -> Option<&str> {
    let b = LlvmTy::type_body(ctx, ty, "llvm.target")?;
    b.trim_start().trim_start_matches('<').trim_start().strip_prefix('"')?.split('"').next()
}

/// `LLVM_LoadableType`（上游 `isLoadableType`）：有大小的 LLVM 类型——不是 void、函数、不透明结构体
pub struct LLVM_LoadableType;

impl TypeConstraint for LLVM_LoadableType {
    fn holds(ctx: &Context, ty: Ty) -> bool {
        let valid = LLVM_Type::holds(ctx, ty);
        if !valid || matches!(llvm_name(ctx, ty), Some("void" | "func" | "label" | "metadata")) || *ctx.ty_data(ty) == TypeData::Token || llvm_name(ctx, ty) == Some("token") {
            return false;
        }
        let opaque = llvm_name(ctx, ty) == Some("struct") && LlvmTy::type_body(ctx, ty, "llvm.struct").is_some_and(|b| b.contains("opaque"));
        // target 扩展类型只有支持访存的（`supportsMemOps`：spirv.*、aarch64.svcount）才可读写
        let target_no_mem = llvm_name(ctx, ty) == Some("target") && !target_ext_name(ctx, ty).is_some_and(|n| n.starts_with("spirv.") || n == "aarch64.svcount");
        !opaque && !target_no_mem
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
        let byte = |t: Ty| Body::name_ty(ctx, t) == Some("llvm.byte");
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
        let fields = (Body::name_ty(ctx, res) == Some("llvm.struct")).then_some(()).and_then(|()| Some([LlvmTy::element_type(ctx, res, &[0])?, LlvmTy::element_type(ctx, res, &[1])?]));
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
            let aggregate = matches!(Body::name_ty(ctx, t), Some("llvm.array" | "llvm.struct"));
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
            t = match Body::name_ty(ctx, t) {
                Some("llvm.struct") => {
                    if k == DYNAMIC_INDEX {
                        return Err(format!("expected index {pos} indexing a struct to be constant").into());
                    }
                    LlvmTy::element_type(ctx, t, &[k]).ok_or_else(|| format!("index {pos} indexing a struct is out of bounds"))?
                }
                Some("llvm.array") => LlvmTy::element_type(ctx, t, &[0]).ok_or_else(|| format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(ctx, t)))?,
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
        let tags = tags.and_then(|a| Body::array(ctx, a)).unwrap_or(&[]);
        if tags.iter().any(|&t| Body::str(ctx, t).is_none()) {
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
    let items = |a: Attr| Body::array(ctx, a).map_or(0, <[Attr]>::len);
    if let Some(xs) = Body::array(ctx, data) {
        if !xs.iter().all(|&v| matches!(ctx.attr_data(v), AttrData::SymbolRef(p) if p.len() == 1) || Body::of(ctx, v, "llvm.zero").is_some()) {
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

impl Constraint<(&Attr,)> for IFuncLinkage {
    fn check(ctx: &Context, (linkage,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        let l = LlvmTy::dialect_word(ctx, *linkage, "llvm.linkage").unwrap_or("external");
        if matches!(l, "external" | "internal" | "private" | "weak" | "weak_odr" | "linkonce" | "linkonce_odr") {
            Ok(())
        } else {
            Err(format!("'{l}' linkage not supported in ifuncs, available options: private, internal, linkonce, weak, linkonce_odr, weak_odr, or external linkage").into())
        }
    }
}

/// 方言属性 `#<name><..>` 才是该种属性（上游在属性转换时就拒绝，报错同上游的后半句）
fn prop_kind(ctx: &Context, field: &str, a: Attr, name: &str) -> Result<(), crate::VerifyMsg> {
    if Body::name(ctx, a) == Some(name) {
        return Ok(());
    }
    Err(format!("Invalid attribute `{field}` in property conversion: {}", Printer::attr_text(ctx, a)).into())
}

/// `llvm.blocktag` 的 `tag` 是 `#llvm.blocktag<..>`
pub struct BlockTag;

impl Constraint<(&Attr,)> for BlockTag {
    fn check(ctx: &Context, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(ctx, "tag", *a, "llvm.blocktag")
    }
}

/// `llvm.intr.dbg.label` 的 `label` 是 `#llvm.di_label<..>`
pub struct DbgLabel;

impl Constraint<(&Attr,)> for DbgLabel {
    fn check(ctx: &Context, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(ctx, "label", *a, "llvm.di_label")
    }
}

/// `llvm.intr.experimental.noalias.scope.decl` 的 `scope` 是 `#llvm.alias_scope<..>`
pub struct NoAliasScopeDecl;

impl Constraint<(&Attr,)> for NoAliasScopeDecl {
    fn check(ctx: &Context, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(ctx, "scope", *a, "llvm.alias_scope")
    }
}

/// `llvm.mlir.constant`（上游 `ConstantOp::verify` 的结构部分：字符串、结构体、target 扩展类型、属性种类与结果类型的搭配）
pub struct Constant;

impl Constraint<(&Attr, Ty)> for Constant {
    fn check(ctx: &Context, (value, ty): (&Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let value = ctx.attr_data(*value);
        let name = Body::name_ty(ctx, ty);
        if let AttrData::Str { text, .. } = value {
            let text = ctx.sym_str(*text);
            // 含不合法 UTF-8 字节的不核对长度
            let n = if text.contains(LlvmTy::is_raw_byte) { 0 } else { text.len() };
            let arr = name == Some("llvm.array");
            let ok = arr && LlvmTy::element_type(ctx, ty, &[0]).is_some_and(|e| e == Ty::I8) && LlvmTy::element_type(ctx, ty, &[i64::try_from(n).unwrap_or(i64::MAX).saturating_sub(1).max(0)]).is_some() && (n == 0 || LlvmTy::element_type(ctx, ty, &[i64::try_from(n).unwrap_or(0)]).is_none());
            return if ok { Ok(()) } else { Err(format!("expected array type of {n} i8 elements for the string constant").into()) };
        }
        match name {
            Some("llvm.struct") => {
                let AttrData::Array(xs) = value else { return Err(String::from("expected array attribute for struct type").into()) };
                let mut count = 0usize;
                while LlvmTy::element_type(ctx, ty, &[i64::try_from(count).unwrap_or(i64::MAX)]).is_some() {
                    count += 1;
                }
                if xs.len() != count {
                    return Err(format!("expected array attribute of size {count}").into());
                }
                for (i, &a) in xs.iter().enumerate() {
                    let et = LlvmTy::element_type(ctx, ty, &[i64::try_from(i).unwrap_or(0)]).unwrap_or(Ty::NONE);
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
                Ok(())
            }
            Some("llvm.target") => Err(String::from("does not support target extension type.").into()),
            _ => match value {
                AttrData::Builtin { name: n, body, ty: Some(at) } if matches!(ctx.sym_str(*n), "dense" | "sparse" | "dense_resource") => elements_constant(ctx, ctx.sym_str(*n), ctx.sym_str(*body), *at, ty, name),
                AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Bool(_) => match value.own_type().and_then(|t| ctx.ty_data(t).float()) {
                    Some(k) => float_semantics(ctx, k, ty),
                    None if !matches!(value, AttrData::Float { .. }) && !matches!(ctx.ty_data(ty), TypeData::Integer { .. }) => Err(String::from("expected integer type").into()),
                    None => Ok(()),
                },
                AttrData::Array(_) if name != Some("llvm.array") => Err(String::from("expected array or struct type for array attribute").into()),
                _ => Ok(()),
            },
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
fn elements_constant(ctx: &Context, kind: &str, body: &str, at: Ty, ty: Ty, ext: Option<&str>) -> Result<(), crate::VerifyMsg> {
    if Shaped::of(ty, ctx).and_then(|s| s.shape).is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))) {
        let splat = kind == "dense" && !body.trim_start().starts_with('[');
        return if splat { Ok(()) } else { Err(String::from("scalable vector type requires a splat attribute").into()) };
    }
    let is_vector = Shaped::of(ty, ctx).is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector);
    if !is_vector && ext != Some("llvm.array") {
        return Err(String::from("expected vector or array type").into());
    }
    // 结果的元素个数与元素类型：vector 直接取；!llvm.array 逐层取第 0 个元素（嵌套数组个数相乘）
    let (count, elem) = if is_vector {
        (Shaped::count_of(ty, ctx), Shaped::elem_of(ty, ctx))
    } else {
        let (mut n, mut t) = (Some(1usize), ty);
        while Body::name_ty(ctx, t) == Some("llvm.array") {
            let mut k = 0usize;
            while LlvmTy::element_type(ctx, t, &[i64::try_from(k).unwrap_or(i64::MAX)]).is_some() {
                k += 1;
            }
            n = n.and_then(|n| n.checked_mul(k));
            t = LlvmTy::element_type(ctx, t, &[0]).unwrap_or(Ty::NONE);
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
        let Some(name) = target_ext_name(ctx, res) else { return Ok(()) };
        if name.starts_with("spirv.") { Ok(()) } else { Err(String::from("target extension type does not support zero-initializer").into()) }
    }
}
