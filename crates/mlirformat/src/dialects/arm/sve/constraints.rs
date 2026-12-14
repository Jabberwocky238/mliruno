//! arm SVE 部分的约束（上游 `ArmSVE.td`）：类型约束 `SVEPredicate` / `SVBoolMask` / `SVEPredicateMask` / `SVEVector`，
//! 以及各 op 的 `PredOpTrait` / `TypesMatchWith`（报错 "failed to verify that <说明>"，同上游）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Dim, OpId, Shaped, ShapedKind, Type, ValueId};

use crate::{Constraint, SsaCfg, TypeConstraint};

/// vector 的各维（含可伸缩标记）与元素类型
fn vector<'t, 'a>(ty: &'t Type<'a>) -> Option<(&'t [Dim], &'t Type<'a>)> {
    let s = ty.shaped().filter(|s| s.kind == ShapedKind::Vector)?;
    Some((s.shape.as_deref()?, &s.elem))
}

/// 一维可伸缩 i1 vector，基数在 `ns` 中
fn pred_of(ty: &Type<'_>, ns: &[i64]) -> bool {
    vector(ty).is_some_and(|(d, e)| matches!(d, [Dim::Scalable(n)] if ns.contains(n)) && *e == Type::I1)
}

/// `SVEPredicate`（ArmSVE.td 的那个，summary 与 ArmSME.td 的不同）：`vector<[1|2|4|8|16]xi1>`
pub struct SVEPredicate;

impl TypeConstraint for SVEPredicate {
    fn holds(ty: &Type<'_>) -> bool {
        pred_of(ty, &[16, 8, 4, 2, 1])
    }

    fn summary() -> String {
        String::from("vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, or vector<[16]xi1>")
    }
}

/// 秩至少为 1、只有末维可伸缩且基数在 `ns` 中的 i1 vector（上游 `VectorWithTrailingDimScalableOfSizeAndType<ns, [I1]>`）
fn trailing_mask(ty: &Type<'_>, ns: &[i64]) -> bool {
    vector(ty).is_some_and(|(d, e)| match d.split_last() {
        Some((Dim::Scalable(n), rest)) => ns.contains(n) && !rest.iter().any(|x| matches!(x, Dim::Scalable(_))) && *e == Type::I1,
        _ => false,
    })
}

/// `SVBoolMask`：`SVBool` 推广到秩 ≥ 1（末维 `[16]`）
pub struct SVBoolMask;

impl TypeConstraint for SVBoolMask {
    fn holds(ty: &Type<'_>) -> bool {
        trailing_mask(ty, &[16])
    }

    fn summary() -> String {
        String::from("trailing scalable vector of 1-bit signless integer values with dim -1 having a size of {16}")
    }
}

/// `SVEPredicateMask`：`SVEPredicate` 推广到秩 ≥ 1
pub struct SVEPredicateMask;

impl TypeConstraint for SVEPredicateMask {
    fn holds(ty: &Type<'_>) -> bool {
        trailing_mask(ty, &[16, 8, 4, 2, 1])
    }

    fn summary() -> String {
        String::from("trailing scalable vector of 1-bit signless integer values with dim -1 having a size of {16, 8, 4, 2, 1}")
    }
}

/// `SVEVector`：一维可伸缩，`[2]` × i64 / f64、`[4]` × i32 / f32、`[8]` × i16 / f16 / bf16、`[16]` × i8
pub struct SVEVector;

impl TypeConstraint for SVEVector {
    fn holds(ty: &Type<'_>) -> bool {
        use mlircontext::FloatKind as K;
        vector(ty).is_some_and(|(d, e)| match d {
            [Dim::Scalable(2)] => *e == Type::int(64) || *e == Type::Float(K::F64),
            [Dim::Scalable(4)] => *e == Type::int(32) || *e == Type::Float(K::F32),
            [Dim::Scalable(8)] => *e == Type::int(16) || matches!(e, Type::Float(K::F16 | K::BF16)),
            [Dim::Scalable(16)] => *e == Type::int(8),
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
fn with_i1(ty: &Type<'_>) -> Option<Type<'static>> {
    let s = ty.shaped()?;
    Some(Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: alloc::boxed::Box::new(Type::I1), extras: alloc::vec::Vec::new() })))
}

/// 带掩码的算术（`masked.*`）：`mask` 是 `src1` 的形状换成 i1 元素
pub struct MaskMatchesOperands;

impl Constraint<(&ValueId, &ValueId)> for MaskMatchesOperands {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (mask, src1): (&ValueId, &ValueId)) -> Result<(), String> {
        if with_i1(ssa.value(*src1).ty()).as_ref() == Some(ssa.value(*mask).ty()) {
            return Ok(());
        }
        fail("mask has i1 element type and same shape as operands")
    }
}

/// `convert_to_svbool`：结果是源的末维换成 `[16]`
pub struct ToSvbool;

impl Constraint<(&ValueId, &Type<'static>)> for ToSvbool {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        if super::svbool(ssa.value(*source).ty()) == *result {
            return Ok(());
        }
        fail("expected corresponding svbool type widened to [16]xi1")
    }
}

/// `convert_from_svbool`：源是结果的末维换成 `[16]`
pub struct FromSvbool;

impl Constraint<(&ValueId, &Type<'static>)> for FromSvbool {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        if super::svbool(result) == *ssa.value(*source).ty() {
            return Ok(());
        }
        fail("expected corresponding svbool type widened to [16]xi1")
    }
}
