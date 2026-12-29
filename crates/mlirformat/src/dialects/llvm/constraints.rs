//! llvm 方言自己的类型约束（`LLVMOpBase.td` 里只有本方言用的），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3），
//! 名字同 ODS，summary 逐字同上游。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;
use alloc::boxed::Box;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, Interners, OpId, ShapedKind, Ty, Type, TypeData, ValueId};

use super::common::{element_type, llvm_nested_type};
use super::AtomicOrdering;
use crate::shaped::{Shaped, dialect_type};
use crate::{Cases, Constraint, ContextConstraint, LLVM_AnyAggregate, LLVM_AnyFloat, LLVM_Type, Printer, SsaCfg, StructParams, TypeConstraint, VerifyMsg};

/// `!llvm.<名字>` 类型的名字
fn llvm_name(itn: &Interners, ty: Ty) -> Option<&str> {
    dialect_type(itn, ty)?.strip_prefix("llvm.")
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

/// 名为 `want` 的方言类型的尖括号正文（含尖括号）
fn type_body<'t>(itn: &'t Interners, ty: Ty, want: &str) -> Option<&'t str> {
    match itn.ty_data(ty) {
        TypeData::Extended { name, body, .. } if itn.sym_str(*name) == want => body.map(|b| itn.sym_str(b)),
        _ => None,
    }
}

/// `!llvm.ptr` 的地址空间；不是指针为 `None`
fn ptr_space(itn: &Interners, ty: Ty) -> Option<u32> {
    super::LlvmPtr::of(ty, itn).map(|p| p.space)
}

/// `!llvm.target<"name", ..>` 的名字
fn target_ext_name(itn: &Interners, ty: Ty) -> Option<&str> {
    let b = type_body(itn, ty, "llvm.target")?;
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
        let opaque = llvm_name(itn, ty) == Some("struct") && type_body(itn, ty, "llvm.struct").is_some_and(|b| b.contains("opaque"));
        // target 扩展类型只有支持访存的（`supportsMemOps`：spirv.*、aarch64.svcount）才可读写
        let target_no_mem = llvm_name(itn, ty) == Some("target") && !target_ext_name(itn, ty).is_some_and(|n| n.starts_with("spirv.") || n == "aarch64.svcount");
        !opaque && !target_no_mem
    }

    fn summary() -> String {
        String::from("LLVM type with size")
    }
}

// ---- 手写校验（上游 `LLVMDialect.cpp` 的 `verify()`），报错文字同上游（不带 op 名，由宏加） ----

/// 一维 vector 的（元素个数，元素类型）；不是 vector 为 `None`
fn vector_of(itn: &Interners, ty: Ty) -> Option<(i64, Ty)> {
    let s = Shaped::vector(ty, itn)?;
    let n = s.shape?.first().map(i64::from)?;
    Some((n, s.elem))
}

/// 上游 `extractVectorElementType`
fn elem_of(itn: &Interners, ty: Ty) -> Ty {
    vector_of(itn, ty).map_or(ty, |(_, e)| e)
}

fn int_width(itn: &Interners, ty: Ty) -> Option<u32> {
    match itn.ty_data(ty) {
        TypeData::Integer { width, .. } => Some(*width),
        _ => None,
    }
}

/// `llvm.zext` / `llvm.sext`（上游 `verifyExtOp`）
pub struct ExtOp;

impl Constraint<(Ty, Ty)> for ExtOp {
    fn check(itn: &Interners, (arg, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let a = arg;
        let (iw, ow) = match (vector_of(itn, a), vector_of(itn, res)) {
            (Some((n, ie)), Some((m, oe))) => {
                if n != m {
                    return Err(VerifyMsg::plain("input and output vectors are of incompatible shape"));
                }
                (int_width(itn, ie), int_width(itn, oe))
            }
            (Some(_), None) => return Err(VerifyMsg::plain("input type is a vector but output type is an integer")),
            (None, Some(_)) => return Err(VerifyMsg::plain("input type is an integer but output type is a vector")),
            (None, None) => (int_width(itn, a), int_width(itn, res)),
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
        let (se, de) = (elem_of(itn, a), elem_of(itn, res));
        let byte = |t: Ty| dialect_type(itn, t) == Some("llvm.byte");
        if byte(se) || byte(de) {
            return Ok(());
        }
        let (src, dst) = (ptr_space(itn, se), ptr_space(itn, de));
        match (src, dst) {
            (None, None) => Ok(()),
            (Some(s), Some(d)) => {
                if vector_of(itn, res).is_some() && vector_of(itn, a).is_none() {
                    Err(String::from("cannot cast pointer to vector of pointers").into())
                } else if vector_of(itn, res).is_none() && vector_of(itn, a).is_some() {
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
        let fields = (dialect_type(itn, res) == Some("llvm.struct")).then_some(()).and_then(|()| Some([element_type(itn, res, &[0])?, element_type(itn, res, &[1])?]));
        let two = element_type(itn, res, &[2]).is_none();
        match fields {
            Some([a, b]) if two && a == t && b == t => Ok(()),
            _ => Err(format!("expected result type to be an homogeneous struct with two elements matching the operand type, but got '{res}'", res = Printer::type_text(itn, res)).into()),
        }
    }
}

/// 期望的指针向量类型：`ptrs` 的元素类型、`n` 个
fn ptrs_like(itn: &Interners, ptrs: Ty, n: i64) -> Ty {
    itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(Box::from([Dim::Static(n)])), elem: elem_of(itn, ptrs), extras: Box::default() })
}

/// `llvm.intr.masked.gather`：指针向量与结果向量个数相同
pub struct MaskedGather;

impl Constraint<(Ty, Ty)> for MaskedGather {
    fn check(itn: &Interners, (ptrs, res): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = vector_of(itn, res) else { return Ok(()) };
        let want = ptrs_like(itn, p, n);
        if p != want { Err(format!("expected operand #1 type to be '{want}'", want = Printer::type_text(itn, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.intr.masked.scatter`：指针向量与值向量个数相同
pub struct MaskedScatter;

impl Constraint<(Ty, Ty)> for MaskedScatter {
    fn check(itn: &Interners, (value, ptrs): (Ty, Ty)) -> Result<(), crate::VerifyMsg> {
        let p = ptrs;
        let Some((n, _)) = vector_of(itn, value) else { return Ok(()) };
        let want = ptrs_like(itn, p, n);
        if p != want { Err(format!("expected operand #2 type to be '{want}'", want = Printer::type_text(itn, want)).into()) } else { Ok(()) }
    }
}

/// `llvm.fence`：只能是 acquire / release / acq_rel / seq_cst
pub struct Fence;

impl Constraint<(&AtomicOrdering,)> for Fence {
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
fn atomic_mem(itn: &Interners, ty: Ty, ordering: Option<AtomicOrdering>, alignment: &Option<Attribute<'static>>, syncscope: &Option<Attribute<'static>>, bad: [AtomicOrdering; 2]) -> Result<(), crate::VerifyMsg> {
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

impl Constraint<(Ty, &Option<AtomicOrdering>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for AtomicLoad {
    fn check(itn: &Interners, (res, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(itn, res, *o, align, scope, [AtomicOrdering::Release, AtomicOrdering::AcqRel])
    }
}

/// `llvm.store` 的原子访问
pub struct AtomicStore;

impl Constraint<(Ty, &Option<AtomicOrdering>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for AtomicStore {
    fn check(itn: &Interners, (value, o, align, scope): (Ty, &Option<AtomicOrdering>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        atomic_mem(itn, value, *o, align, scope, [AtomicOrdering::Acquire, AtomicOrdering::AcqRel])
    }
}

/// `llvm.return`：与所在 `llvm.func` 的返回类型一致
pub struct Return;

impl ContextConstraint<(&Vec<ValueId>,)> for Return {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (arg,): (&Vec<ValueId>,)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.interners();
        let Some(f) = ssa.op(op).ancestors().find_map(|o| ssa.op(o).get::<super::LLVMFuncOp>()) else { return Ok(()) };
        let Attribute::Type(ft) = &f.function_type else { return Ok(()) };
        let Some(ret) = func_result(itn, itn.legacy_ty(ft)) else { return Ok(()) };
        let void = dialect_type(itn, ret) == Some("llvm.void");
        match (void, arg.first()) {
            (true, None) => Ok(()),
            (true, Some(_)) => Err(String::from("expected no operands").into()),
            (false, None) => Err(String::from("expected 1 operand").into()),
            (false, Some(v)) if ssa.value(*v).ty_id() != ret => Err(String::from("mismatching result types").into()),
            _ => Ok(()),
        }
    }
}

/// `!llvm.func<ret (args)>` 的返回类型
fn func_result(itn: &Interners, ft: Ty) -> Option<Ty> {
    let body = type_body(itn, ft, "llvm.func")?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
    let mut depth = 0i32;
    for (i, c) in body.char_indices() {
        match c {
            '<' | '[' | '{' => depth += 1,
            '>' | ']' | '}' => depth -= 1,
            '(' if depth == 0 => return llvm_nested_type(itn, body[..i].trim()),
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// `llvm.extractvalue`：按 `position` 取下去的类型与结果一致
pub struct ExtractValue;

impl Constraint<(Ty, &Attribute<'static>, Ty)> for ExtractValue {
    fn check(itn: &Interners, (container, position, res): (Ty, &Attribute<'static>, Ty)) -> Result<(), crate::VerifyMsg> {
        let c = container;
        let mut t = c;
        for idx in position.ints().unwrap_or_default() {
            let aggregate = matches!(dialect_type(itn, t), Some("llvm.array" | "llvm.struct"));
            t = match element_type(itn, t, &[idx]) {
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

impl Constraint<(&[Ty], &Attribute<'static>, &Attribute<'static>, &Option<Attribute<'static>>)> for Gep {
    fn check(itn: &Interners, (dynamic, raw, elem, flags): (&[Ty], &Attribute<'static>, &Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let raw = raw.ints().unwrap_or_default();
        if raw.iter().filter(|&&k| k == DYNAMIC_INDEX).count() != dynamic.len() {
            return Err(String::from("expected as many dynamic indices as specified in 'rawConstantIndices'").into());
        }
        if flags.as_ref().and_then(Attribute::as_i64) == Some(1) {
            return Err(String::from("'inbounds_flag' cannot be used directly.").into());
        }
        let Attribute::Type(elem) = elem else { return Ok(()) };
        let mut t = itn.legacy_ty(elem);
        for (pos, &k) in raw.iter().enumerate().skip(1) {
            t = match dialect_type(itn, t) {
                Some("llvm.struct") => {
                    if k == DYNAMIC_INDEX {
                        return Err(format!("expected index {pos} indexing a struct to be constant").into());
                    }
                    element_type(itn, t, &[k]).ok_or_else(|| format!("index {pos} indexing a struct is out of bounds"))?
                }
                Some("llvm.array") => element_type(itn, t, &[0]).ok_or_else(|| format!("type '{}' cannot be indexed (index #{pos})", Printer::type_text(itn, t)))?,
                _ => match vector_of(itn, t) {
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

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for OperandBundles {
    fn check(_: &Interners, (sizes, tags): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), crate::VerifyMsg> {
        let n = sizes.ints().map_or(0, |v| v.len());
        let tags: &[Attribute<'static>] = match tags {
            Some(Attribute::Array(xs)) => xs,
            _ => &[],
        };
        if tags.iter().any(|t| !matches!(t, Attribute::Str { .. })) {
            return Err(VerifyMsg::plain("operand bundle tag must be a StringAttr"));
        }
        if n != tags.len() {
            return Err(VerifyMsg::plain(format!("expected {n} operand bundle tags, but actually got {}", tags.len())));
        }
        Ok(())
    }
}

/// 上游 `satisfiesLLVMModule`：所在的 op 是模块（`builtin.module`）
fn at_module_level(ssa: &SsaCfg<'_>, op: OpId) -> Result<(), crate::VerifyMsg> {
    match ssa.op(op).parent_op() {
        Some(p) if !ssa.op(p).is::<crate::dialects::builtin::ModuleOp>() => Err(String::from("must appear at the module level").into()),
        _ => Ok(()),
    }
}

/// `llvm.linker_options`：只在模块里
pub struct LinkerOptions;

impl ContextConstraint<(&Attribute<'static>,)> for LinkerOptions {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, _: (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        at_module_level(ssa, op)
    }
}

/// `llvm.module_flags`：只在模块里，每项是 `#llvm.mlir.module_flag`，非 require 的键不重复
pub struct ModuleFlags;

impl ContextConstraint<(&Attribute<'static>,)> for ModuleFlags {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (flags,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        at_module_level(ssa, op)?;
        let Attribute::Array(xs) = flags else { return Ok(()) };
        let mut seen: Vec<String> = Vec::new();
        for f in xs {
            // 实现 ModuleFlagAttrInterface 的属性：#llvm.mlir.module_flag，以及 rocdl 的两种 OOB 模式（行为固定为 max）
            let (behavior, key) = if let Some(inner) = f.case_of("llvm.mlir.module_flag") {
                let mut parts = inner.splitn(3, ',').map(str::trim);
                (parts.next().unwrap_or(""), parts.next().unwrap_or("").trim_matches('"'))
            } else if f.case_of("rocdl.buffer_oob_mode_flag").is_some() {
                ("max", "amdgpu.buffer.oob.mode")
            } else if f.case_of("rocdl.tbuffer_oob_mode_flag").is_some() {
                ("max", "amdgpu.tbuffer.oob.mode")
            } else {
                return Err(String::from("expected a module flag attribute").into());
            };
            if behavior == "require" {
                continue;
            }
            if seen.iter().any(|k| k == key) {
                return Err(format!("expected module flag key '{key}' to be unique for non-require flags").into());
            }
            seen.push(String::from(key));
        }
        Ok(())
    }
}

/// `checkGlobalXtorData` 与三组个数相同
fn xtors(what: &str, fns: &Attribute<'_>, priorities: &Attribute<'_>, data: &Attribute<'_>) -> Result<(), crate::VerifyMsg> {
    let items = |a: &Attribute<'_>| match a {
        Attribute::Array(xs) => xs.len(),
        _ => 0,
    };
    if let Attribute::Array(xs) = data {
        if !xs.iter().all(|v| matches!(v, Attribute::SymbolRef(p) if p.len() == 1) || v.case_of("llvm.zero").is_some() || v.to_string() == "#llvm.zero") {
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

impl Constraint<(&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for GlobalCtors {
    fn check(_: &Interners, (c, p, d): (&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        xtors("ctors", c, p, d)
    }
}

/// `llvm.mlir.global_dtors`
pub struct GlobalDtors;

impl Constraint<(&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for GlobalDtors {
    fn check(_: &Interners, (c, p, d): (&Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), crate::VerifyMsg> {
        xtors("dtors", c, p, d)
    }
}

/// `llvm.mlir.ifunc`：只支持部分链接方式
pub struct IFuncLinkage;

impl Constraint<(&Attribute<'static>,)> for IFuncLinkage {
    fn check(_: &Interners, (linkage,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        let l = linkage.case_of("llvm.linkage").unwrap_or("external").trim();
        if matches!(l, "external" | "internal" | "private" | "weak" | "weak_odr" | "linkonce" | "linkonce_odr") {
            Ok(())
        } else {
            Err(format!("'{l}' linkage not supported in ifuncs, available options: private, internal, linkonce, weak, linkonce_odr, weak_odr, or external linkage").into())
        }
    }
}

/// 方言属性 `#<name><..>` 才是该种属性（上游在属性转换时就拒绝，报错同上游的后半句）
fn prop_kind(field: &str, a: &Attribute<'_>, names: &[&str]) -> Result<(), crate::VerifyMsg> {
    match a {
        Attribute::Extended { ext, .. } if names.iter().any(|n| *n == &*ext.name) => Ok(()),
        _ => Err(format!("Invalid attribute `{field}` in property conversion: {a}").into()),
    }
}

/// `llvm.blocktag` 的 `tag` 是 `#llvm.blocktag<..>`
pub struct BlockTag;

impl Constraint<(&Attribute<'static>,)> for BlockTag {
    fn check(_: &Interners, (a,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        prop_kind("tag", a, &["llvm.blocktag"])
    }
}

/// `llvm.intr.dbg.label` 的 `label` 是 `#llvm.di_label<..>`
pub struct DbgLabel;

impl Constraint<(&Attribute<'static>,)> for DbgLabel {
    fn check(_: &Interners, (a,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        prop_kind("label", a, &["llvm.di_label"])
    }
}

/// `llvm.intr.experimental.noalias.scope.decl` 的 `scope` 是 `#llvm.alias_scope<..>`
pub struct NoAliasScopeDecl;

impl Constraint<(&Attribute<'static>,)> for NoAliasScopeDecl {
    fn check(_: &Interners, (a,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        prop_kind("scope", a, &["llvm.alias_scope"])
    }
}

/// `llvm.landingpad`：所在函数有 personality；没有 cleanup 时至少一个子句；非数组子句只能是 null / addressof / addressof 的 bitcast
pub struct Landingpad;

impl ContextConstraint<(&Vec<ValueId>, &bool)> for Landingpad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands, cleanup): (&Vec<ValueId>, &bool)) -> Result<(), crate::VerifyMsg> {
        if let Some(f) = ssa.op(op).ancestors().find_map(|o| ssa.op(o).get::<super::LLVMFuncOp>()) {
            if f.personality.is_none() {
                return Err(VerifyMsg::plain("llvm.landingpad needs to be in a function with a personality"));
            }
        }
        if !*cleanup && operands.is_empty() {
            return Err(VerifyMsg::plain("landingpad instruction expects at least one clause or cleanup attribute"));
        }
        for (i, &v) in operands.iter().enumerate() {
            if dialect_type(ssa.interners(), ssa.value(v).ty_id()) == Some("llvm.array") {
                continue;
            }
            let def = ssa.value(v).defining_op();
            let is = |o: Option<OpId>, name: &str| o.is_some_and(|o| ssa.op(o).name() == name);
            if is(def, "llvm.bitcast") {
                let arg = def.map(|d| ssa.op(d).operand(0));
                if arg.is_some_and(|a| is(ssa.value(a).defining_op(), "llvm.mlir.addressof")) {
                    continue;
                }
                return Err(VerifyMsg::plain("constant clauses expected"));
            }
            if is(def, "llvm.mlir.zero") || is(def, "llvm.mlir.addressof") {
                continue;
            }
            return Err(VerifyMsg::plain(format!("clause #{i} is not a known constant - null, addressof, bitcast")));
        }
        Ok(())
    }
}

/// `llvm.func`：链接方式、内联属性的搭配、函数里 landingpad / resume 的类型一致
pub struct Func;

impl ContextConstraint<(&Option<Attribute<'static>>, &bool, &bool, &bool)> for Func {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (linkage, no_inline, always_inline, optimize_none): (&Option<Attribute<'static>>, &bool, &bool, &bool)) -> Result<(), crate::VerifyMsg> {
        let l = linkage.as_ref().and_then(|a| a.case_of("llvm.linkage")).unwrap_or("external").trim();
        if l == "common" {
            return Err(String::from("functions cannot have 'common' linkage").into());
        }
        let o = ssa.op(op);
        let external = o.regions().first().is_none_or(|&r| ssa.region(r).blocks().is_empty());
        if external {
            if l != "external" && l != "extern_weak" {
                return Err(String::from("external functions must have 'external' or 'extern_weak' linkage").into());
            }
            return Ok(());
        }
        if *no_inline && *always_inline {
            return Err(VerifyMsg::plain("no_inline and always_inline attributes are incompatible"));
        }
        if *optimize_none && !*no_inline {
            return Err(String::from("with optimize_none must also be no_inline").into());
        }
        let mut seen: Option<Ty> = None;
        for x in o.preorder().skip(1) {
            let (ty, msg) = match ssa.op(x).name() {
                "llvm.landingpad" => (ssa.value(ssa.op(x).results()[0]).ty_id(), "'llvm.landingpad' should have a consistent result type inside a function"),
                "llvm.resume" => (ssa.value(ssa.op(x).operand(0)).ty_id(), "'llvm.resume' should have a consistent input type inside a function"),
                _ => continue,
            };
            match seen {
                None => seen = Some(ty),
                Some(t) if t != ty => return Err(VerifyMsg::plain(msg)),
                _ => {}
            }
        }
        Ok(())
    }
}

/// `llvm.mlir.constant`（上游 `ConstantOp::verify` 的结构部分：字符串、结构体、target 扩展类型、属性种类与结果类型的搭配）
pub struct Constant;

impl Constraint<(&Attribute<'static>, Ty)> for Constant {
    fn check(itn: &Interners, (value, ty): (&Attribute<'static>, Ty)) -> Result<(), crate::VerifyMsg> {
        let name = dialect_type(itn, ty);
        if let Attribute::Str { .. } = value {
            let n = value.text().map(|s| s.len()).unwrap_or(0);
            let arr = name == Some("llvm.array");
            let ok = arr && element_type(itn, ty, &[0]).is_some_and(|e| e == Ty::I8) && element_type(itn, ty, &[i64::try_from(n).unwrap_or(i64::MAX).saturating_sub(1).max(0)]).is_some() && (n == 0 || element_type(itn, ty, &[i64::try_from(n).unwrap_or(0)]).is_none());
            return if ok { Ok(()) } else { Err(format!("expected array type of {n} i8 elements for the string constant").into()) };
        }
        match name {
            Some("llvm.struct") => {
                let Attribute::Array(xs) = value else { return Err(String::from("expected array attribute for struct type").into()) };
                let mut count = 0usize;
                while element_type(itn, ty, &[i64::try_from(count).unwrap_or(i64::MAX)]).is_some() {
                    count += 1;
                }
                if xs.len() != count {
                    return Err(format!("expected array attribute of size {count}").into());
                }
                for (i, a) in xs.iter().enumerate() {
                    let et = element_type(itn, ty, &[i64::try_from(i).unwrap_or(0)]).unwrap_or(Ty::NONE);
                    if !matches!(itn.ty_data(et), TypeData::Integer { .. } | TypeData::Index | TypeData::Float(_)) {
                        return Err(String::from("expected struct element types to be floating point type or integer type").into());
                    }
                    let own = match a {
                        Attribute::Int { ty, .. } | Attribute::Float { ty, .. } => ty.clone(),
                        Attribute::Bool(_) => Some(Type::I1),
                        _ => return Err(String::from("expected element of array attribute to be floating point or integer").into()),
                    };
                    if own.is_some_and(|t| itn.legacy_ty(&t) != et) {
                        return Err(format!("struct element at index {i} is of wrong type").into());
                    }
                }
                Ok(())
            }
            Some("llvm.target") => Err(String::from("does not support target extension type.").into()),
            _ => match value {
                Attribute::Builtin { name: n, body, ty: Some(at) } if matches!(&**n, "dense" | "sparse" | "dense_resource") => elements_constant(itn, n, body, itn.legacy_ty(at), ty, name),
                Attribute::Float { ty: Some(Type::Float(k)), .. } | Attribute::Int { ty: Some(Type::Float(k)), .. } => float_semantics(itn, k, ty),
                Attribute::Int { .. } | Attribute::Bool(_) if !matches!(itn.ty_data(ty), TypeData::Integer { .. }) && !matches!(value, Attribute::Int { ty: Some(Type::Float(_)), .. }) => Err(String::from("expected integer type").into()),
                Attribute::Array(_) if name != Some("llvm.array") => Err(String::from("expected array or struct type for array attribute").into()),
                _ => Ok(()),
            },
        }
    }
}

/// 上游 `verifyFloatSemantics`：浮点属性配浮点类型须同语义，配整数类型须同位宽
fn float_semantics(itn: &Interners, k: &mlircontext::FloatKind, ty: Ty) -> Result<(), crate::VerifyMsg> {
    match itn.ty_data(ty) {
        TypeData::Float(t) if t != k => Err(String::from("attribute and type have different float semantics").into()),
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
        while dialect_type(itn, t) == Some("llvm.array") {
            let mut k = 0usize;
            while element_type(itn, t, &[i64::try_from(k).unwrap_or(i64::MAX)]).is_some() {
                k += 1;
            }
            n = n.and_then(|n| n.checked_mul(k));
            t = element_type(itn, t, &[0]).unwrap_or(Ty::NONE);
        }
        (n, t)
    };
    if let (Some(c), Some(a)) = (count, Shaped::count_of(at, itn)) {
        if c != a {
            return Err(format!("type and attribute have a different number of elements: {c} vs. {a}").into());
        }
    }
    match itn.ty_data(Shaped::elem_of(at, itn)) {
        TypeData::Float(k) => float_semantics(itn, k, elem),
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

/// 所在模块的数据布局里地址空间 0 指针的下标位宽（`!llvm.ptr` 的 `dense<[大小, abi, pref(, 下标)]>`）；缺省 64
fn ptr_index_bits(ssa: &SsaCfg<'_>, op: OpId) -> u32 {
    let Some(m) = ssa.op(op).ancestors().find(|&o| ssa.op(o).is::<crate::dialects::builtin::ModuleOp>()) else { return 64 };
    let Some(spec) = ssa.op(m).data().attr(ssa.interners(), "dlti.dl_spec") else { return 64 };
    let text = spec.to_string();
    // 两种写法：`#dlti.dl_entry<!llvm.ptr, dense<[..]>>` 与 `#dlti.dl_spec<!llvm.ptr = dense<[..]>>`（地址空间 0，即后面不跟 `<`）
    let Some(i) = text.match_indices("!llvm.ptr").map(|(i, _)| i + "!llvm.ptr".len()).find(|&i| text[i..].trim_start().starts_with([',', '='])) else { return 64 };
    let Some(j) = text[i..].find("dense<[") else { return 64 };
    let rest = &text[i + j + "dense<[".len()..];
    let nums: Vec<u32> = rest.split(']').next().unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect();
    nums.get(3).or(nums.first()).copied().unwrap_or(64)
}

/// `llvm.ptrtoaddr`：结果整数位宽等于数据布局里指针的下标位宽
pub struct PtrToAddr;

impl ContextConstraint<(Ty,)> for PtrToAddr {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (res,): (Ty,)) -> Result<(), crate::VerifyMsg> {
        let itn = ssa.interners();
        let Some(w) = int_width(itn, elem_of(itn, res)) else { return Ok(()) };
        let bits = ptr_index_bits(ssa, op);
        if w == bits { Ok(()) } else { Err(format!("bit-width of integer result type '{}' must match the pointer bitwidth ({bits}) specified in the datalayout", Printer::type_text(itn, elem_of(itn, res))).into()) }
    }
}

/// `#llvm.blockaddress<function = @f, tag = <id = n>>` 里的函数名与标签号
fn block_addr(a: &Attribute<'_>) -> Option<(String, String)> {
    let f = a.struct_param("function")?.strip_prefix('@')?.trim_matches('"');
    let id = a.struct_nested_param("tag", "id")?;
    Some((String::from(f), String::from(id)))
}

/// `llvm.blockaddress`：引用的函数里有同号的 `llvm.blocktag`
pub struct BlockAddress;

impl ContextConstraint<(&Attribute<'static>,)> for BlockAddress {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        let missing = || String::from("expects an existing block label target in the referenced function");
        let Some((f, id)) = block_addr(a) else { return Err(missing().into()) };
        let func = ssa.block(ssa.top()).ops().flat_map(|t| ssa.op(t).preorder()).find(|&o| {
            ssa.op(o).get::<super::LLVMFuncOp>().is_some_and(|g| matches!(&g.sym_name, Attribute::Str { lit, .. } if &**lit == f))
        });
        let Some(func) = func else { return Err(missing().into()) };
        let found = ssa.op(func).preorder().any(|o| {
            ssa.op(o).get::<super::BlockTagOp>().is_some_and(|t| t.tag.to_string().split("id = ").nth(1).and_then(|x| x.split('>').next()).map(str::trim) == Some(id.as_str()))
        });
        if found { Ok(()) } else { Err(missing().into()) }
    }
}
