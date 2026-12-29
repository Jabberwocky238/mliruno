//! arm NEON 部分的约束（上游 `ArmNeon.td`）：类型约束 `NeonVectorOfLength`，以及 `smull` / `sdot` / `2d.sdot` 的
//! `TypesMatchWith` / `PredOpTrait`（报错 "failed to verify that <说明>"，同上游）。

use alloc::format;
use alloc::string::String;
use core::marker::PhantomData;

use mlircontext::{Dim, Interners, ShapedKind, Signedness, Ty, TypeData};

use crate::shaped::Shaped;
use crate::{Constraint, TypeConstraint};

/// 定长 vector 的各维与元素类型
fn fixed(itn: &Interners, ty: Ty) -> Option<(alloc::vec::Vec<i64>, Ty)> {
    let s = Shaped::vector(ty, itn)?;
    let dims = s.shape?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    Some((dims, s.elem))
}

/// 定长 vector，元素是 `width` 位的无符号性整数
fn vector_of(itn: &Interners, dims: &[i64], width: u32) -> Ty {
    let elem = itn.ty(TypeData::Integer { signedness: Signedness::Signless, width });
    itn.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(dims.iter().map(|&n| Dim::Static(n)).collect()), elem, extras: Default::default() })
}

/// `NeonVectorOfLength<N, T>`：形状正好是 `[N]` 的定长 vector，元素满足 `T`
pub struct NeonVectorOfLength<const N: i64, T>(PhantomData<T>);

impl<const N: i64, T: TypeConstraint> TypeConstraint for NeonVectorOfLength<N, T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        fixed(itn, ty).is_some_and(|(d, e)| d == [N] && T::holds(itn, e))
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

impl Constraint<(Ty, Ty)> for SmullWidened {
    fn check(itn: &Interners, (a, res): (Ty, Ty)) -> Result<(), String> {
        let Some((d, e)) = fixed(itn, a) else { return Ok(()) };
        let Some(w) = Shaped::bit_width_of(e, itn) else { return Ok(()) };
        if vector_of(itn, &d, w * 2) == res {
            return Ok(());
        }
        fail("res has same vector shape and element bitwidth scaled by 2 as a")
    }
}

/// `sdot`：结果是 `vector<(b 的第 0 维 / 4) x i32>`
pub struct SdotResult;

impl Constraint<(Ty, Ty)> for SdotResult {
    fn check(itn: &Interners, (b, res): (Ty, Ty)) -> Result<(), String> {
        let Some((d, _)) = fixed(itn, b) else { return Ok(()) };
        let Some(&n) = d.first() else { return Ok(()) };
        if vector_of(itn, &[n / 4], 32) == res {
            return Ok(());
        }
        fail("res has the same number of elements as operand b")
    }
}

/// `2d.sdot`：`a` 一维、`b` 二维、`b` 4 列、`b` 的行数等于 `a` 的长度（四条 `PredOpTrait`，依次报）
pub struct Sdot2dShapes;

impl Constraint<(Ty, Ty)> for Sdot2dShapes {
    fn check(itn: &Interners, (a, b): (Ty, Ty)) -> Result<(), String> {
        let (Some((da, _)), Some((db, _))) = (fixed(itn, a), fixed(itn, b)) else { return Ok(()) };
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
