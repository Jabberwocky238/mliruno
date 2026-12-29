//! xevm 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `XeVMDialect.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::{String, ToString};

use mlircontext::{Attr, FloatKind, Interners, ShapedKind, Ty, TypeData};

use crate::{Constraint, Printer};
use crate::shaped::Shaped;

/// 类型的查询，`traits` 与 `verifys` 里的约束共用
pub(crate) struct XevmTy;

impl XevmTy {
    pub(crate) fn float(itn: &Interners, ty: Ty, ks: &[FloatKind]) -> bool {
        matches!(itn.ty_data(ty), TypeData::Float(k) if ks.contains(k))
    }
}

fn is_vector(itn: &Interners, ty: Ty) -> bool {
    Shaped::of(ty, itn).is_some_and(|s| s.kind == ShapedKind::Vector)
}

/// 一维定长向量
fn vec1(itn: &Interners, ty: Ty) -> bool {
    is_vector(itn, ty) && Shaped::dims_of(ty, itn).is_some_and(|d| d.len() == 1 && d[0] >= 0) && Shaped::of(ty, itn).is_some_and(|s| !s.shape.is_some_and(|sh| sh.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_)))))
}

fn signless(itn: &Interners, ty: Ty, ws: &[u32]) -> bool {
    Shaped::int_width_of(ty, itn).is_some_and(|(w, s)| s == mlircontext::Signedness::Signless && ws.contains(&w))
}

fn any_int(itn: &Interners, ty: Ty, ws: &[u32]) -> bool {
    Shaped::int_width_of(ty, itn).is_some_and(|(w, _)| ws.contains(&w))
}

/// 上游 `verify1DBlockArg`
fn block_1d(itn: &Interners, ty: Ty) -> Result<(), String> {
    if !is_vector(itn, ty) {
        return Ok(());
    }
    let n = Shaped::dims_of(ty, itn).unwrap_or_default().iter().product::<i64>();
    if Shaped::bit_width_of(ty, itn).unwrap_or(0) / 8 == 1 {
        if matches!(n, 2 | 4 | 8 | 16) { Ok(()) } else { Err(String::from("vector size must be 2, 4, 8 or 16 for 8-bit element type")) }
    } else if matches!(n, 2 | 4 | 8) {
        Ok(())
    } else {
        Err(String::from("vector size must be 2, 4 or 8 for element type > 8 bits"))
    }
}

/// `xevm.blockload`：`BlockLoadOp::verify`
pub struct BlockLoad;

impl Constraint<(Ty,)> for BlockLoad {
    fn check(itn: &Interners, (res,): (Ty,)) -> Result<(), String> {
        block_1d(itn, res)
    }
}

/// `xevm.blockstore`：`BlockStoreOp::verify`
pub struct BlockStore;

impl Constraint<(Ty,)> for BlockStore {
    fn check(itn: &Interners, (val,): (Ty,)) -> Result<(), String> {
        block_1d(itn, val)
    }
}

/// `xevm.mma` / `xevm.mma_mx`：`MMAOp::verify` / `MMAMxOp::verify`
pub struct Mma;

impl Constraint<(Option<Ty>, Ty)> for Mma {
    fn check(_: &Interners, (c, d): (Option<Ty>, Ty)) -> Result<(), String> {
        match c {
            Some(c) if c != d => Err(String::from("type of C operand must match result type")),
            _ => Ok(()),
        }
    }
}

/// `xevm.truncf` / `xevm.extf`：`TruncfOp::verify` / `ExtfOp::verify`（`narrow` 为 truncf）
fn convert(itn: &Interners, src: Ty, dst: Ty, narrow: bool) -> Result<(), String> {
    if is_vector(itn, src) != is_vector(itn, dst) {
        return Err(String::from("both src and dst should be vector types or both should be scalar types"));
    }
    let (s, d) = (Shaped::bit_width_of(src, itn).unwrap_or(0), Shaped::bit_width_of(dst, itn).unwrap_or(0));
    if narrow && s <= d {
        return Err(String::from("dst element bitwidth should be less than src element bitwidth"));
    }
    if !narrow && s >= d {
        return Err(String::from("dst element bitwidth should be greater than src element bitwidth"));
    }
    Ok(())
}

/// `xevm.truncf`
pub struct XevmTruncf;

impl Constraint<(Ty, Ty)> for XevmTruncf {
    fn check(itn: &Interners, (src, dst): (Ty, Ty)) -> Result<(), String> {
        convert(itn, src, dst, true)
    }
}

/// `xevm.extf`
pub struct XevmExtf;

impl Constraint<(Ty, Ty)> for XevmExtf {
    fn check(itn: &Interners, (src, dst): (Ty, Ty)) -> Result<(), String> {
        convert(itn, src, dst, false)
    }
}

/// `xevm.memfence`：`scope` 是 `XeVM_MemScopeAttr`，`addrspace` 是 `XeVM_AddrSpaceAttr`
pub struct Memfence;

impl Constraint<(&Attr, &Option<Attr>)> for Memfence {
    fn check(itn: &Interners, (&scope, &addrspace): (&Attr, &Option<Attr>)) -> Result<(), String> {
        let case = |a: Attr| Printer::attr_text(itn, a).rsplit('<').next().unwrap_or("").trim_end_matches('>').trim().to_string();
        if !matches!(case(scope).as_str(), "lane" | "subgroup" | "workgroup" | "cluster" | "device" | "system") {
            return Err(String::from("attribute 'scope' failed to satisfy constraint: Describe memory scopes"));
        }
        if let Some(a) = addrspace
            && !matches!(case(a).as_str(), "private" | "global" | "constant" | "shared" | "generic")
        {
            return Err(String::from("attribute 'addrspace' failed to satisfy constraint: Describe address spaces"));
        }
        Ok(())
    }
}

/// ODS 匿名约束（`BlockLoadOp` 的结果 / `BlockStoreOp` 的值）：标量或一维定长向量，元素 i8 / i16 / i32 / i64
#[allow(non_camel_case_types)]
pub struct XeVM_1DBlockOperand;

impl crate::TypeConstraint for XeVM_1DBlockOperand {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8, 16, 32, 64]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer or fixed-length vector of 8-bit signless integer or 16-bit signless integer or 32-bit signless integer or 64-bit signless integer values of ranks 1")
    }
}

/// ODS 匿名约束（mma 的 a / b / c / d、blockstore2d 的值）：一维定长向量，元素 i8 / i16 / i32 / f32 / tf32 / f16 / bf16
#[allow(non_camel_case_types)]
pub struct XeVM_MatrixElemVector;

impl crate::TypeConstraint for XeVM_MatrixElemVector {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let e = Shaped::elem_of(ty, itn);
        vec1(itn, ty) && (any_int(itn, e, &[8, 16, 32]) || XevmTy::float(itn, e, &[FloatKind::F32, FloatKind::TF32, FloatKind::F16, FloatKind::BF16]))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit integer or 16-bit integer or 32-bit integer or 32-bit float or tf32 type or 16-bit float or bfloat16 type values of ranks 1")
    }
}

/// ODS 匿名约束（truncf 的结果 / extf 的源）：i8 / i4 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_NarrowInt;

impl crate::TypeConstraint for XeVM_NarrowInt {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8, 4]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit signless integer or 4-bit signless integer values of ranks 1 or 8-bit signless integer or 4-bit signless integer")
    }
}

/// ODS 匿名约束（truncf 的源 / extf 的结果）：f16 / bf16 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_HalfFloat;

impl crate::TypeConstraint for XeVM_HalfFloat {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| XevmTy::float(itn, t, &[FloatKind::F16, FloatKind::BF16]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 16-bit float or bfloat16 type values of ranks 1 or 16-bit float or bfloat16 type")
    }
}

/// ODS 匿名约束（mma_mx 的 scale）：i8 或其一维定长向量
#[allow(non_camel_case_types)]
pub struct XeVM_ScaleOperand;

impl crate::TypeConstraint for XeVM_ScaleOperand {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let ok = |t: Ty| signless(itn, t, &[8]);
        ok(ty) || (vec1(itn, ty) && ok(Shaped::elem_of(ty, itn)))
    }
    fn summary() -> String {
        String::from("fixed-length vector of 8-bit signless integer values of ranks 1 or 8-bit signless integer")
    }
}
