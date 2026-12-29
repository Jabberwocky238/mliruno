//! llvm 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `LLVMOpBase.td`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Attr, AttrData, Dim, FloatKind, Interners, ShapedKind, Ty, TypeData};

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
    pub(crate) fn nested_type(itn: &Interners, s: &str) -> Option<Ty> {
        const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
        let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
        if LLVM_TYPES.contains(&head) {
            // `array <500 x i32>` 这类类型名和 `<` 之间带空格的写法也收
            return crate::Cursor::parse_type(itn, &alloc::format!("!llvm.{head}{}", s[head.len()..].trim_start())).ok();
        }
        crate::Cursor::parse_type(itn, s).ok()
    }

    /// 聚合类型 `ty` 按 `pos` 一层层取下去的元素类型（MLIR 的 `getInsertExtractValueElementType`）；
    /// `ty` 不是 `!llvm.struct` / `!llvm.array` 或下标越界时为 `None`
    pub(crate) fn element_type(itn: &Interners, ty: Ty, pos: &[i64]) -> Option<Ty> {
        let mut t = ty;
        for &i in pos {
            let name = Body::name_ty(itn, t)?;
            let body = Body::of_ty(itn, t, name)?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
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
            t = LlvmTy::nested_type(itn, elem)?;
        }
        Some(t)
    }

    /// 字符串内容里代表一个不合法 UTF-8 字节的字符
    pub(crate) fn is_raw_byte(c: char) -> bool {
        ('\u{10FF00}'..='\u{10FFFF}').contains(&c)
    }

    /// `#<dialect><word>` 里的 `word`；不是这个方言属性时为 `None`
    pub(crate) fn dialect_word<'s>(itn: &'s Interners, a: Attr, dialect: &str) -> Option<&'s str> {
        Body::of(itn, a, dialect)?.strip_prefix('<')?.strip_suffix('>').map(str::trim)
    }

    /// 名为 `want` 的方言类型的尖括号正文（含尖括号）
    pub(crate) fn type_body<'t>(itn: &'t Interners, ty: Ty, want: &str) -> Option<&'t str> {
        Body::of_ty(itn, ty, want).filter(|b| !b.is_empty())
    }

    /// 上游 `extractVectorElementType`
    pub(crate) fn elem_of(itn: &Interners, ty: Ty) -> Ty {
        LlvmTy::vector_of(itn, ty).map_or(ty, |(_, e)| e)
    }

    /// 一维 vector 的（元素个数，元素类型）；不是 vector 为 `None`
    pub(crate) fn vector_of(itn: &Interners, ty: Ty) -> Option<(i64, Ty)> {
        let s = Shaped::vector(ty, itn)?;
        let n = s.shape?.first().map(Shaped::dim_len)?;
        Some((n, s.elem))
    }

    pub(crate) fn int_width(itn: &Interners, ty: Ty) -> Option<u32> {
        match itn.ty_data(ty) {
            TypeData::Integer { width, .. } => Some(*width),
            _ => None,
        }
    }
}

/// `!llvm.<名字>` 类型的名字
fn llvm_name(itn: &Interners, ty: Ty) -> Option<&str> {
    Body::name_ty(itn, ty)?.strip_prefix("llvm.")
}

/// `Token`（CommonTypeConstraints.td）：`!llvm.token` / builtin token
pub struct Token;

impl TypeConstraint for Token {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Token || llvm_name(itn, ty) == Some("token")
    }

    fn summary() -> String {
        String::from("token")
    }
}

/// `LLVM_MetadataType`
pub struct LLVM_MetadataType;

impl TypeConstraint for LLVM_MetadataType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        llvm_name(itn, ty) == Some("metadata")
    }

    fn summary() -> String {
        String::from("LLVM metadata type")
    }
}

/// `LLVM_AnyNonAggregate`：LLVM 兼容、不是结构体 / 数组
pub struct LLVM_AnyNonAggregate;

impl TypeConstraint for LLVM_AnyNonAggregate {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        LLVM_Type::holds(itn, ty) && !LLVM_AnyAggregate::holds(itn, ty)
    }

    fn summary() -> String {
        String::from("LLVM-compatible non-aggregate type")
    }
}

/// `!llvm.ptr` 的地址空间；不是指针为 `None`
fn ptr_space(itn: &Interners, ty: Ty) -> Option<u32> {
    crate::dialects::llvm::LlvmPtr::of(ty, itn).map(|p| p.space)
}

/// `!llvm.target<"name", ..>` 的名字
fn target_ext_name(itn: &Interners, ty: Ty) -> Option<&str> {
    let b = LlvmTy::type_body(itn, ty, "llvm.target")?;
    b.trim_start().trim_start_matches('<').trim_start().strip_prefix('"')?.split('"').next()
}

/// `LLVM_LoadableType`（上游 `isLoadableType`）：有大小的 LLVM 类型——不是 void、函数、不透明结构体
pub struct LLVM_LoadableType;

impl TypeConstraint for LLVM_LoadableType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let valid = LLVM_Type::holds(itn, ty);
        if !valid || matches!(llvm_name(itn, ty), Some("void" | "func" | "label" | "metadata")) || *itn.ty_data(ty) == TypeData::Token || llvm_name(itn, ty) == Some("token") {
            return false;
        }
        let opaque = llvm_name(itn, ty) == Some("struct") && LlvmTy::type_body(itn, ty, "llvm.struct").is_some_and(|b| b.contains("opaque"));
        // target 扩展类型只有支持访存的（`supportsMemOps`：spirv.*、aarch64.svcount）才可读写
        let target_no_mem = llvm_name(itn, ty) == Some("target") && !target_ext_name(itn, ty).is_some_and(|n| n.starts_with("spirv.") || n == "aarch64.svcount");
        !opaque && !target_no_mem
    }

    fn summary() -> String {
        String::from("LLVM type with size")
    }
}

/// `llvm.zext` / `llvm.sext`（上游 `verifyExtOp`）
pub struct ExtOp;

impl Constraint<(Ty, Ty)> for ExtOp {
    fn check(itn: &Interners, (arg, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let a = arg;
        let (iw, ow) = match (LlvmTy::vector_of(itn, a), LlvmTy::vector_of(itn, res)) {
            (Some((n, ie)), Some((m, oe))) => {
                if n != m {
                    return Err(VerifyMsg::plain("input and output vectors are of incompatible shape"));
                }
                (LlvmTy::int_width(itn, ie), LlvmTy::int_width(itn, oe))
            }
            (Some(_), None) => return Err(VerifyMsg::plain("input type is a vector but output type is an integer")),
            (None, Some(_)) => return Err(VerifyMsg::plain("input type is an integer but output type is a vector")),
            (None, None) => (LlvmTy::int_width(itn, a), LlvmTy::int_width(itn, res)),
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
    fn check(itn: &Interners, (arg, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let a = arg;
        let (se, de) = (LlvmTy::elem_of(itn, a), LlvmTy::elem_of(itn, res));
        let byte = |t: Ty| Body::name_ty(itn, t) == Some("llvm.byte");
        if byte(se) || byte(de) {
            return Ok(());
        }
        let (src, dst) = (ptr_space(itn, se), ptr_space(itn, de));
        match (src, dst) {
            (None, None) => Ok(()),
            (Some(s), Some(d)) => {
                if LlvmTy::vector_of(itn, res).is_some() && LlvmTy::vector_of(itn, a).is_none() {
                    Err(String::from("cannot cast pointer to vector of pointers").into())
                } else if LlvmTy::vector_of(itn, res).is_none() && LlvmTy::vector_of(itn, a).is_some() {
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
    fn check(itn: &Interners, (val, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let t = val;
        let fields = (Body::name_ty(itn, res) == Some("llvm.struct")).then_some(()).and_then(|()| Some([LlvmTy::element_type(itn, res, &[0])?, LlvmTy::element_type(itn, res, &[1])?]));
        let two = LlvmTy::element_type(itn, res, &[2]).is_none();
        match fields {
            Some([a, b]) if two && a == t && b == t => Ok(()),
            _ => Err(format!("expected result type to be an homogeneous struct with two elements matching the operand type, but got '{res}'", res = Printer::type_text(itn, res)).into()),
        }
    }
}

/// 期望的指针向量类型：`ptrs` 的元素类型、`n` 个
fn ptrs_like(itn: &Interners, ptrs: Ty, n: i64) -> Ty {
    itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(n)])), elem: LlvmTy::elem_of(itn, ptrs), extras: Box::default() })
}

/// `llvm.intr.masked.gather`：指针向量与结果向量个数相同
pub struct MaskedGather;

impl Constraint<(Ty, Ty)> for MaskedGather {
    fn check(itn: &Interners, (ptrs, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = LlvmTy::vector_of(itn, res) else { return Ok(()) };
        let want = ptrs_like(itn, p, n);
        if p != want { Err(format!("expected operand #1 type to be '{want}'", want = Printer::type_text(itn, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.intr.masked.scatter`：指针向量与值向量个数相同
pub struct MaskedScatter;

impl Constraint<(Ty, Ty)> for MaskedScatter {
    fn check(itn: &Interners, (value, ptrs): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = LlvmTy::vector_of(itn, value) else { return Ok(()) };
        let want = ptrs_like(itn, p, n);
        if p != want { Err(format!("expected operand #2 type to be '{want}'", want = Printer::type_text(itn, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.fence`：只能是 acquire / release / acq_rel / seq_cst
pub struct LlvmFence;

impl Constraint<(&AtomicOrdering,)> for LlvmFence {
    fn check(_: &Interners, (o,): (&AtomicOrdering,)) -> Result<(), crate::VerifyMsg> {
        if matches!(o, AtomicOrdering::NotAtomic | AtomicOrdering::Unordered | AtomicOrdering::Monotonic) {
            Err(String::from("can be given only acquire, release, acq_rel, and seq_cst orderings").into())
        } else {
            Ok(())
        }
    }
}

/// 上游 `isTypeCompatibleWithAtomicOp`（缺省数据布局）：整数 / 指针 / LLVM 浮点，位宽至少 8 且是 2 的幂
fn atomic_ok(itn: &Interners, ty: Ty) -> bool {
    let bits = match itn.ty_data(ty) {
        TypeData::Integer { width, .. } => *width,
        TypeData::Float(k) if LLVM_AnyFloat::holds(itn, ty) => k.bits(),
        _ if ptr_space(itn, ty).is_some() => 64,
        _ => return false,
    };
    bits >= 8 && bits.is_power_of_two()
}

/// 上游 `verifyAtomicMemOp`
fn atomic_mem(itn: &Interners, ty: Ty, ordering: Option<AtomicOrdering>, alignment: Option<Attr>, syncscope: Option<Attr>, bad: [AtomicOrdering; 2]) -> Result<(), crate::VerifyMsg> {
    match ordering {
        Some(o) if o != AtomicOrdering::NotAtomic => {
            if !atomic_ok(itn, ty) {
                return Err(format!("unsupported type '{ty}' for atomic access", ty = Printer::type_text(itn, ty)).into());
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
    fn check(itn: &Interners, (res, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(itn, res, *o, *align, *scope, [AtomicOrdering::Release, AtomicOrdering::AcqRel])
    }
}

/// `llvm.store` 的原子访问
pub struct AtomicStore;

impl Constraint<(Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)> for AtomicStore {
    fn check(itn: &Interners, (value, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(itn, value, *o, *align, *scope, [AtomicOrdering::Acquire, AtomicOrdering::AcqRel])
    }
}

/// `llvm.extractvalue`：按 `position` 取下去的类型与结果一致
pub struct ExtractValue;

impl Constraint<(Ty, &Attr, Ty)> for ExtractValue {
    fn check(itn: &Interners, (container, position, res): (Ty, &Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let c = container;
        let mut t = c;
        for idx in Const::ints_of(itn, *position).unwrap_or_default() {
            let aggregate = matches!(Body::name_ty(itn, t), Some("llvm.array" | "llvm.struct"));
            t = match LlvmTy::element_type(itn, t, &[idx]) {
                Some(x) => x,
                None if aggregate => return Err(format!("position out of bounds: {idx}").into()),
                None => return Err(format!("expected LLVM IR structure/array type, got: '{}'", Printer::type_text(itn, t)).into()),
            };
        }
        if t != res {
            return Err(format!("Type mismatch: extracting from '{c}' should produce '{t}' but this op returns '{res}'", c = Printer::type_text(itn, c), res = Printer::type_text(itn, res), t = Printer::type_text(itn, t)).into());
        }
        Ok(())
    }
}

/// `llvm.getelementptr`：动态下标个数、`inbounds_flag`、结构体下标是常量且不越界
pub struct Gep;

const DYNAMIC_INDEX: i64 = i32::MIN as i64;

impl Constraint<(&[Ty], &Attr, &Attr, &Option<Attr>)> for Gep {
    fn check(itn: &Interners, (dynamic, raw, elem, flags): (&[Ty], &Attr, &Attr, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let raw = Const::ints_of(itn, *raw).unwrap_or_default();
        if raw.iter().filter(|&&k| k == DYNAMIC_INDEX).count() != dynamic.len() {
            return Err(String::from("expected as many dynamic indices as specified in 'rawConstantIndices'").into());
        }
        if flags.and_then(|a| itn.attr_data(a).as_i64()) == Some(1) {
            return Err(String::from("'inbounds_flag' cannot be used directly.").into());
        }
        let AttrData::Type(elem) = itn.attr_data(*elem) else { return Ok(()) };
        let mut t = *elem;
        for (pos, &k) in raw.iter().enumerate().skip(1) {
            t = match Body::name_ty(itn, t) {
                Some("llvm.struct") => {
                    if k == DYNAMIC_INDEX {
                        return Err(format!("expected index {pos} indexing a struct to be constant").into());
                    }
                    LlvmTy::element_type(itn, t, &[k]).ok_or_else(|| format!("index {pos} indexing a struct is out of bounds"))?
                }
                Some("llvm.array") => LlvmTy::element_type(itn, t, &[0]).ok_or_else(|| format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(itn, t)))?,
                _ => match LlvmTy::vector_of(itn, t) {
                    Some((_, e)) => e,
                    None => return Err(format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(itn, t)).into()),
                },
            };
        }
        Ok(())
    }
}

/// 上游 `verifyOperandBundles`：标签都是字符串、个数等于操作数组数
pub struct OperandBundles;

impl Constraint<(&Attr, &Option<Attr>)> for OperandBundles {
    fn check(itn: &Interners, (sizes, tags): (&Attr, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let n = Const::ints_of(itn, *sizes).map_or(0, |v| v.len());
        let tags = tags.and_then(|a| Body::array(itn, a)).unwrap_or(&[]);
        if tags.iter().any(|&t| Body::str(itn, t).is_none()) {
            return Err(VerifyMsg::plain("operand bundle tag must be a StringAttr"));
        }
        if n != tags.len() {
            return Err(VerifyMsg::plain(format!("expected {n} operand bundle tags, but actually got {}", tags.len())));
        }
        Ok(())
    }
}

/// `checkGlobalXtorData` 与三组个数相同
fn xtors(itn: &Interners, what: &str, fns: Attr, priorities: Attr, data: Attr) -> Result<(), crate::VerifyMsg> {
    let items = |a: Attr| Body::array(itn, a).map_or(0, <[Attr]>::len);
    if let Some(xs) = Body::array(itn, data) {
        if !xs.iter().all(|&v| matches!(itn.attr_data(v), AttrData::SymbolRef(p) if p.len() == 1) || Body::of(itn, v, "llvm.zero").is_some()) {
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
    fn check(itn: &Interners, (c, p, d): (&Attr, &Attr, &Attr)) -> Result<(), crate::VerifyMsg> {
        xtors(itn, "ctors", *c, *p, *d)
    }
}

/// `llvm.mlir.global_dtors`
pub struct GlobalDtors;

impl Constraint<(&Attr, &Attr, &Attr)> for GlobalDtors {
    fn check(itn: &Interners, (c, p, d): (&Attr, &Attr, &Attr)) -> Result<(), crate::VerifyMsg> {
        xtors(itn, "dtors", *c, *p, *d)
    }
}

/// `llvm.mlir.ifunc`：只支持部分链接方式
pub struct IFuncLinkage;

impl Constraint<(&Attr,)> for IFuncLinkage {
    fn check(itn: &Interners, (linkage,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        let l = LlvmTy::dialect_word(itn, *linkage, "llvm.linkage").unwrap_or("external");
        if matches!(l, "external" | "internal" | "private" | "weak" | "weak_odr" | "linkonce" | "linkonce_odr") {
            Ok(())
        } else {
            Err(format!("'{l}' linkage not supported in ifuncs, available options: private, internal, linkonce, weak, linkonce_odr, weak_odr, or external linkage").into())
        }
    }
}

/// 方言属性 `#<name><..>` 才是该种属性（上游在属性转换时就拒绝，报错同上游的后半句）
fn prop_kind(itn: &Interners, field: &str, a: Attr, name: &str) -> Result<(), crate::VerifyMsg> {
    if Body::name(itn, a) == Some(name) {
        return Ok(());
    }
    Err(format!("Invalid attribute `{field}` in property conversion: {}", Printer::attr_text(itn, a)).into())
}

/// `llvm.blocktag` 的 `tag` 是 `#llvm.blocktag<..>`
pub struct BlockTag;

impl Constraint<(&Attr,)> for BlockTag {
    fn check(itn: &Interners, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(itn, "tag", *a, "llvm.blocktag")
    }
}

/// `llvm.intr.dbg.label` 的 `label` 是 `#llvm.di_label<..>`
pub struct DbgLabel;

impl Constraint<(&Attr,)> for DbgLabel {
    fn check(itn: &Interners, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(itn, "label", *a, "llvm.di_label")
    }
}

/// `llvm.intr.experimental.noalias.scope.decl` 的 `scope` 是 `#llvm.alias_scope<..>`
pub struct NoAliasScopeDecl;

impl Constraint<(&Attr,)> for NoAliasScopeDecl {
    fn check(itn: &Interners, (a,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        prop_kind(itn, "scope", *a, "llvm.alias_scope")
    }
}

/// `llvm.mlir.constant`（上游 `ConstantOp::verify` 的结构部分：字符串、结构体、target 扩展类型、属性种类与结果类型的搭配）
pub struct Constant;

impl Constraint<(&Attr, Ty)> for Constant {
    fn check(itn: &Interners, (value, ty): (&Attr, Ty)) -> Result<(), crate::VerifyMsg> {
        let value = itn.attr_data(*value);
        let name = Body::name_ty(itn, ty);
        if let AttrData::Str { text, .. } = value {
            let text = itn.sym_str(*text);
            // 含不合法 UTF-8 字节的不核对长度
            let n = if text.contains(LlvmTy::is_raw_byte) { 0 } else { text.len() };
            let arr = name == Some("llvm.array");
            let ok = arr && LlvmTy::element_type(itn, ty, &[0]).is_some_and(|e| e == Ty::I8) && LlvmTy::element_type(itn, ty, &[i64::try_from(n).unwrap_or(i64::MAX).saturating_sub(1).max(0)]).is_some() && (n == 0 || LlvmTy::element_type(itn, ty, &[i64::try_from(n).unwrap_or(0)]).is_none());
            return if ok { Ok(()) } else { Err(format!("expected array type of {n} i8 elements for the string constant").into()) };
        }
        match name {
            Some("llvm.struct") => {
                let AttrData::Array(xs) = value else { return Err(String::from("expected array attribute for struct type").into()) };
                let mut count = 0usize;
                while LlvmTy::element_type(itn, ty, &[i64::try_from(count).unwrap_or(i64::MAX)]).is_some() {
                    count += 1;
                }
                if xs.len() != count {
                    return Err(format!("expected array attribute of size {count}").into());
                }
                for (i, &a) in xs.iter().enumerate() {
                    let et = LlvmTy::element_type(itn, ty, &[i64::try_from(i).unwrap_or(0)]).unwrap_or(Ty::NONE);
                    if !matches!(itn.ty_data(et), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)) {
                        return Err(String::from("expected struct element types to be floating point type or integer type").into());
                    }
                    let own = match itn.attr_data(a) {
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
                AttrData::Builtin { name: n, body, ty: Some(at) } if matches!(itn.sym_str(*n), "dense" | "sparse" | "dense_resource") => elements_constant(itn, itn.sym_str(*n), itn.sym_str(*body), *at, ty, name),
                AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Bool(_) => match value.own_type().and_then(|t| itn.ty_data(t).float()) {
                    Some(k) => float_semantics(itn, k, ty),
                    None if !matches!(value, AttrData::Float { .. }) && !matches!(itn.ty_data(ty), TypeData::Integer { .. }) => Err(String::from("expected integer type").into()),
                    None => Ok(()),
                },
                AttrData::Array(_) if name != Some("llvm.array") => Err(String::from("expected array or struct type for array attribute").into()),
                _ => Ok(()),
            },
        }
    }
}

/// 上游 `verifyFloatSemantics`：浮点属性配浮点类型须同语义，配整数类型须同位宽
fn float_semantics(itn: &Interners, k: FloatKind, ty: Ty) -> Result<(), crate::VerifyMsg> {
    match itn.ty_data(ty) {
        TypeData::Float(t) if *t != k => Err(String::from("attribute and type have different float semantics").into()),
        TypeData::Integer { width, .. } if *width != k.bits() => Err(format!("expected integer type of width {}", k.bits()).into()),
        _ => Ok(()),
    }
}

/// `llvm.mlir.constant` 的 ElementsAttr（dense / sparse / dense_resource）分支：可伸缩 vector 只收 splat；
/// 其余须是 vector 或 `!llvm.array`，元素个数相同，元素类型搭配同标量
fn elements_constant(itn: &Interners, kind: &str, body: &str, at: Ty, ty: Ty, ext: Option<&str>) -> Result<(), crate::VerifyMsg> {
    if Shaped::of(ty, itn).and_then(|s| s.shape).is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_)))) {
        let splat = kind == "dense" && !body.trim_start().starts_with('[');
        return if splat { Ok(()) } else { Err(String::from("scalable vector type requires a splat attribute").into()) };
    }
    let is_vector = Shaped::of(ty, itn).is_some_and(|s| s.kind == mlircontext::ShapedKind::Vector);
    if !is_vector && ext != Some("llvm.array") {
        return Err(String::from("expected vector or array type").into());
    }
    // 结果的元素个数与元素类型：vector 直接取；!llvm.array 逐层取第 0 个元素（嵌套数组个数相乘）
    let (count, elem) = if is_vector {
        (Shaped::count_of(ty, itn), Shaped::elem_of(ty, itn))
    } else {
        let (mut n, mut t) = (Some(1usize), ty);
        while Body::name_ty(itn, t) == Some("llvm.array") {
            let mut k = 0usize;
            while LlvmTy::element_type(itn, t, &[i64::try_from(k).unwrap_or(i64::MAX)]).is_some() {
                k += 1;
            }
            n = n.and_then(|n| n.checked_mul(k));
            t = LlvmTy::element_type(itn, t, &[0]).unwrap_or(Ty::NONE);
        }
        (n, t)
    };
    if let (Some(c), Some(a)) = (count, Shaped::count_of(at, itn)) {
        if c != a {
            return Err(format!("type and attribute have a different number of elements: {c} vs. {a}").into());
        }
    }
    match itn.ty_data(Shaped::elem_of(at, itn)) {
        TypeData::Float(k) => float_semantics(itn, *k, elem),
        TypeData::Integer { .. } if !matches!(itn.ty_data(elem), TypeData::Integer { .. }) => Err(String::from("expected integer element type for integer elements attribute").into()),
        _ => Ok(()),
    }
}

/// `llvm.mlir.zero`：target 扩展类型只有 `spirv.*` 能零初始化
pub struct Zero;

impl Constraint<(Ty,)> for Zero {
    fn check(itn: &Interners, (res,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let Some(name) = target_ext_name(itn, res) else { return Ok(()) };
        if name.starts_with("spirv.") { Ok(()) } else { Err(String::from("target extension type does not support zero-initializer").into()) }
    }
}
