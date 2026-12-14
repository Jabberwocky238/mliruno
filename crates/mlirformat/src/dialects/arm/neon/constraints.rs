//! arm NEON 部分的约束（上游 `ArmNeon.td`）：类型约束 `NeonVectorOfLength`，以及 `smull` / `sdot` / `2d.sdot` 的
//! `TypesMatchWith` / `PredOpTrait`（报错 "failed to verify that <说明>"，同上游）。

use alloc::format;
use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{Context, Dim, IntoStatic, OpId, ShapedKind, Type, ValueId};

use crate::{Constraint, SsaCfg, TypeConstraint};

/// 定长 vector 的各维与元素类型
fn fixed<'t, 'a>(ty: &'t Type<'a>) -> Option<(alloc::vec::Vec<i64>, &'t Type<'a>)> {
    let s = ty.shaped().filter(|s| s.kind == ShapedKind::Vector)?;
    let dims = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    Some((dims, &s.elem))
}

/// `NeonVectorOfLength<N, T>`：形状正好是 `[N]` 的定长 vector，元素满足 `T`
pub struct NeonVectorOfLength<const N: i64, T>(PhantomData<T>);

impl<const N: i64, T: TypeConstraint> TypeConstraint for NeonVectorOfLength<N, T> {
    fn holds(ty: &Type<'_>) -> bool {
        fixed(ty).is_some_and(|(d, e)| d == [N] && T::holds(e))
    }

    fn summary() -> String {
        format!("a vector with length {N} of {} values", T::summary())
    }
}

fn fail(what: &str) -> Result<(), String> {
    Err(format!("failed to verify that {what}"))
}

/// `smull`：结果是 `a` 的同形状、元素位宽翻倍（`scaleElementBitwidth(2)`）
pub struct SmullWidened;

impl Constraint<(&ValueId, &Type<'static>)> for SmullWidened {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, res): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let Some((d, e)) = fixed(ssa.value(*a).ty()) else { return Ok(()) };
        let Some(w) = e.bit_width() else { return Ok(()) };
        if Type::vector(&d, &alloc::vec![false; d.len()], Type::int(w * 2)).into_static() == *res {
            return Ok(());
        }
        fail("res has same vector shape and element bitwidth scaled by 2 as a")
    }
}

/// `sdot`：结果是 `vector<(b 的第 0 维 / 4) x i32>`
pub struct SdotResult;

impl Constraint<(&ValueId, &Type<'static>)> for SdotResult {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (b, res): (&ValueId, &Type<'static>)) -> Result<(), String> {
        let Some((d, _)) = fixed(ssa.value(*b).ty()) else { return Ok(()) };
        let Some(&n) = d.first() else { return Ok(()) };
        if Type::vector(&[n / 4], &[false], Type::int(32)).into_static() == *res {
            return Ok(());
        }
        fail("res has the same number of elements as operand b")
    }
}

/// `2d.sdot`：`a` 一维、`b` 二维、`b` 4 列、`b` 的行数等于 `a` 的长度（四条 `PredOpTrait`，依次报）
pub struct Sdot2dShapes;

impl Constraint<(&ValueId, &ValueId)> for Sdot2dShapes {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b): (&ValueId, &ValueId)) -> Result<(), String> {
        let (Some((da, _)), Some((db, _))) = (fixed(ssa.value(*a).ty()), fixed(ssa.value(*b).ty())) else { return Ok(()) };
        if da.len() != 1 {
            return fail("operand `a` should be 1-dimensional");
        }
        if db.len() != 2 {
            return fail("operand `b` should be 2-dimensional");
        }
        if db[1] != 4 {
            return fail("operand `b` should have 4 columns");
        }
        if db[0] != da[0] {
            return fail("operand `b` should have as many rows as the size of operand `a`");
        }
        Ok(())
    }
}
