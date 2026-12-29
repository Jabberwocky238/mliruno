//! arm_sve 子方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `ArmSVE.td`。报错同上游。

use alloc::format;
use alloc::boxed::Box;
use alloc::string::String;

use mlircontext::{Dim, Interners, Ty, TypeData};

use crate::{Constraint, TypeConstraint};
use crate::shaped::Shaped;

/// vector 的各维（含可伸缩标记）与元素类型
fn vector(itn: &Interners, ty: Ty) -> Option<(&[Dim], Ty)> {
    let s = Shaped::vector(ty, itn)?;
    Some((s.shape?, s.elem))
}

/// 一维可伸缩 i1 vector，基数在 `ns` 中
fn pred_of(itn: &Interners, ty: Ty, ns: &[i64]) -> bool {
    vector(itn, ty).is_some_and(|(d, e)| matches!(d, [Dim::Scalable(n)] if ns.contains(n)) && e == Ty::I1)
}

/// `SvePredicate`（ArmSVE.td 的那个，summary 与 ArmSME.td 的不同）：`vector<[1|2|4|8|16]xi1>`
pub struct SvePredicate;

impl TypeConstraint for SvePredicate {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        pred_of(itn, ty, &[16, 8, 4, 2, 1])
    }

    fn summary() -> String {
        String::from("vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, or vector<[16]xi1>")
    }
}

/// 秩至少为 1、只有末维可伸缩且基数在 `ns` 中的 i1 vector（上游 `VectorWithTrailingDimScalableOfSizeAndType<ns, [I1]>`）
fn trailing_mask(itn: &Interners, ty: Ty, ns: &[i64]) -> bool {
    vector(itn, ty).is_some_and(|(d, e)| match d.split_last() {
        Some((Dim::Scalable(n), rest)) => ns.contains(n) && !rest.iter().any(|x| matches!(x, Dim::Scalable(_))) && e == Ty::I1,
        _ => false,
    })
}

/// `SVBoolMask`：`SVBool` 推广到秩 ≥ 1（末维 `[16]`）
pub struct SVBoolMask;

impl TypeConstraint for SVBoolMask {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        trailing_mask(itn, ty, &[16])
    }

    fn summary() -> String {
        String::from("trailing scalable vector of 1-bit signless integer values with dim -1 having a size of {16}")
    }
}

/// `SVEPredicateMask`：`SvePredicate` 推广到秩 ≥ 1
pub struct SVEPredicateMask;

impl TypeConstraint for SVEPredicateMask {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        trailing_mask(itn, ty, &[16, 8, 4, 2, 1])
    }

    fn summary() -> String {
        String::from("trailing scalable vector of 1-bit signless integer values with dim -1 having a size of {16, 8, 4, 2, 1}")
    }
}

/// `SveVector`：一维可伸缩，`[2]` × i64 / f64、`[4]` × i32 / f32、`[8]` × i16 / f16 / bf16、`[16]` × i8
pub struct SveVector;

impl TypeConstraint for SveVector {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        use mlircontext::FloatKind as K;
        vector(itn, ty).is_some_and(|(d, e)| match d {
            [Dim::Scalable(2)] => e == Ty::I64 || *itn.ty_data(e) == TypeData::Float(K::F64),
            [Dim::Scalable(4)] => e == Ty::I32 || *itn.ty_data(e) == TypeData::Float(K::F32),
            [Dim::Scalable(8)] => e == Ty::I16 || matches!(itn.ty_data(e), TypeData::Float(K::F16 | K::BF16)),
            [Dim::Scalable(16)] => e == Ty::I8,
            _ => false,
        })
    }

    fn summary() -> String {
        String::from("an SVE vector with element size <= 64-bit")
    }
}

fn fail(what: &str) -> Result<(), String> {
    Err(format!("failed to verify that {what}"))
}

/// 形状同 `ty`、元素换成 i1
fn with_i1(itn: &Interners, ty: Ty) -> Option<Ty> {
    let s = Shaped::of(ty, itn)?;
    Some(itn.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.map(Box::from), elem: Ty::I1, extras: Box::default() }))
}

/// 带掩码的算术（`masked.*`）：`mask` 是 `src1` 的形状换成 i1 元素
pub struct MaskMatchesOperands;

impl Constraint<(Ty, Ty)> for MaskMatchesOperands {
    fn check(itn: &Interners, (mask, src1): (Ty, Ty)) -> Result<(), String> {
        if with_i1(itn, src1) == Some(mask) {
            return Ok(());
        }
        fail("mask has i1 element type and same shape as operands")
    }
}

/// `convert_to_svbool`：结果是源的末维换成 `[16]`
pub struct ToSvbool;

impl ToSvbool {
    /// svbool：末维换成 `[16]`（可伸缩）的同形谓词（上游 `convert_to_svbool` / `convert_from_svbool` 的类型变换）
    pub(crate) fn svbool(itn: &Interners, t: Ty) -> Ty {
        let mut data = itn.ty_data(t).clone();
        if let TypeData::Shaped { shape: Some(dims), .. } = &mut data
            && let Some(last) = dims.last_mut()
        {
            *last = Dim::Scalable(16);
        }
        itn.ty(data)
    }
}

impl Constraint<(Ty, Ty)> for ToSvbool {
    fn check(itn: &Interners, (source, result): (Ty, Ty)) -> Result<(), String> {
        if ToSvbool::svbool(itn, source) == result {
            return Ok(());
        }
        fail("expected corresponding svbool type widened to [16]xi1")
    }
}

/// `convert_from_svbool`：源是结果的末维换成 `[16]`
pub struct FromSvbool;

impl Constraint<(Ty, Ty)> for FromSvbool {
    fn check(itn: &Interners, (source, result): (Ty, Ty)) -> Result<(), String> {
        if ToSvbool::svbool(itn, result) == source {
            return Ok(());
        }
        fail("expected corresponding svbool type widened to [16]xi1")
    }
}
