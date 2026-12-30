//! 循环界、静态下标数组与 tensor 类型的公用小工具（MLIR 的 `OpFoldResult`、`dispatchIndexOpFoldResults`、
//! `getValueOrCreateConstantIndexOp`、`tensor::preservesStaticInformation` 一类）

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, OpId, Ty, ValueId, Context};
use mlirformat::{ApInt, Const, Shaped};
use mlirformat::dialects::arith;

use crate::behaviors::region_branch::{Bound, trip_count};
use super::Rewriter;

/// 静态数组里表示"这一项是动态值"（MLIR 的 `ShapedType::kDynamic`）
pub(super) const DYNAMIC: i64 = i64::MIN;


/// 界的常量值
pub(super) fn bound_int(rw: &Rewriter<'_, '_>, b: Bound) -> Option<i64> {
    match b {
        Bound::Index(i) => Some(i),
        Bound::Value(v) => rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()),
    }
}

/// 静态数组与动态值合成一列界（MLIR 的 `getMixedValues`）
pub(super) fn mixed(ctx: &Context, stat: Attr, dynamic: &[ValueId]) -> Vec<Bound> {
    let mut d = dynamic.iter();
    Const::ints_of(ctx, stat)
        .unwrap_or_default()
        .into_iter()
        .map(|x| {
            if x == DYNAMIC {
                Bound::Value(*d.next().expect("动态值个数与静态数组一致"))
            } else {
                Bound::Index(x)
            }
        })
        .collect()
}

/// 一列界拆回动态值与静态数组（MLIR 的 `dispatchIndexOpFoldResults`）
pub(super) fn split(ctx: &Context, bs: &[Bound]) -> (Vec<ValueId>, Attr) {
    let mut dynamic = Vec::new();
    let stat: Vec<i64> = bs
        .iter()
        .map(|b| match *b {
            Bound::Value(v) => {
                dynamic.push(v);
                DYNAMIC
            }
            Bound::Index(i) => i,
        })
        .collect();
    (dynamic, ctx.dense_i64(&stat))
}

/// 常量值的界换成静态的（MLIR 的 `foldDynamicIndexList`）；有改动时为真
pub(super) fn fold_constants(rw: &Rewriter<'_, '_>, bs: &mut [Bound], non_negative: bool, non_zero: bool) -> bool {
    let mut changed = false;
    for b in bs {
        let Bound::Value(v) = *b else { continue };
        let Some(k) = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) else { continue };
        if (non_negative && k < 0) || (non_zero && k == 0) {
            continue;
        }
        *b = Bound::Index(k);
        changed = true;
    }
    changed
}

/// 新建 `arith.constant k : index`
pub(super) fn index_constant(rw: &mut Rewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let c = rw.create(
        &arith::Constant {
            value: Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx),
            result: Ty::INDEX,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op(c).results()[0]
}

/// 界的 SSA 值，静态的就新建常量（MLIR 的 `getValueOrCreateConstantIndexOp`）
pub(super) fn bound_value(rw: &mut Rewriter<'_, '_>, b: Bound, before: OpId) -> ValueId {
    match b {
        Bound::Value(v) => v,
        Bound::Index(k) => index_constant(rw, k, before),
    }
}

/// 有符号循环的静态迭代次数
pub(super) fn trips(rw: &Rewriter<'_, '_>, lb: Bound, ub: Bound, step: Bound) -> Option<u128> {
    let (ssa, fold, ctx) = (rw.ssa(), rw.behaviors().fold(), rw.ctx());
    trip_count(ssa, &|v| fold.constant_ref(ctx, ssa, ssa.value(v).defining_op()?), lb, ub, step, true)
}

/// 有秩 tensor 类型的形状（动态维为 [`DYNAMIC`]）
pub(super) fn tensor_shape(ctx: &Context, t: Ty) -> Option<Vec<i64>> {
    Shaped::tensor(t, ctx)?.dims()
}

/// 与 `t` 元素类型、编码相同、形状为 `shape` 的有秩 tensor 类型
pub(super) fn tensor_like(ctx: &Context, t: Ty, shape: &[i64], keep_encoding: bool) -> Option<Ty> {
    let s = Shaped::of(t, ctx)?;
    let shape: Vec<mlircontext::Dim> = shape.iter().map(|&n| Shaped::dim(n)).collect();
    Some(ctx.shaped(Shaped { kind: mlircontext::ShapedKind::Tensor, shape: Some(&shape), elem: s.elem, extras: if keep_encoding { s.extras } else { &[] } }))
}

/// `target` 是不丢 `source` 里静态信息的有秩 tensor 类型（MLIR 的 `tensor::preservesStaticInformation`）
pub(super) fn preserves_static_information(ctx: &Context, source: Ty, target: Ty) -> bool {
    let (Some(a), Some(b)) = (Shaped::of(source, ctx), Shaped::of(target, ctx)) else { return false };
    let (Some(sa), Some(sb)) = (tensor_shape(ctx, source), tensor_shape(ctx, target)) else { return false };
    a.elem == b.elem && sa.len() == sb.len() && a.extras == b.extras && sa.iter().zip(&sb).all(|(&x, &y)| x == DYNAMIC || y != DYNAMIC)
}
