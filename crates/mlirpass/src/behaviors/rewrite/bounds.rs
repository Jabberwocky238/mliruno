//! 循环界、静态下标数组与 tensor 类型的公用小工具（MLIR 的 `OpFoldResult`、`dispatchIndexOpFoldResults`、
//! `getValueOrCreateConstantIndexOp`、`tensor::preservesStaticInformation` 一类）

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{At, OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlirformat::dialects::tensor;

use crate::behaviors::region_branch::trip_count;
use crate::behaviors::Ofr;
use super::RuleRewriter;

/// 静态数组里表示"这一项是动态值"（MLIR 的 `ShapedType::kDynamic`）
pub(super) const DYNAMIC: i64 = Shaped::DYNAMIC;

/// 界的常量值
pub(super) fn bound_int(rw: &RuleRewriter<'_, '_>, b: Ofr) -> Option<i64> {
    match b {
        Ofr::C(i) => Some(i),
        Ofr::V(v) => rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()),
    }
}

/// 常量值的界换成静态的（MLIR 的 `foldDynamicIndexList`）；有改动时为真
pub(super) fn fold_constants(rw: &RuleRewriter<'_, '_>, bs: &mut [Ofr], non_negative: bool, non_zero: bool) -> bool {
    let mut changed = false;
    for b in bs {
        let Ofr::V(v) = *b else { continue };
        let Some(k) = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) else { continue };
        if (non_negative && k < 0) || (non_zero && k == 0) {
            continue;
        }
        *b = Ofr::C(k);
        changed = true;
    }
    changed
}

/// 新建 `arith.constant k : index`
pub(super) fn index_constant(rw: &mut RuleRewriter<'_, '_>, k: i64, before: OpId) -> ValueId {
    rw.index_const(rw.ctx(), k, At::Before(before))
}

/// 新建 `i1` 常量
pub(super) fn bool_constant(rw: &mut RuleRewriter<'_, '_>, b: bool, before: OpId) -> ValueId {
    rw.int_const(rw.ctx(), 1, i64::from(b), At::Before(before))
}

/// 界的 SSA 值，静态的就新建常量（MLIR 的 `getValueOrCreateConstantIndexOp`）
pub(super) fn bound_value(rw: &mut RuleRewriter<'_, '_>, b: Ofr, before: OpId) -> ValueId {
    match b {
        Ofr::V(v) => v,
        Ofr::C(k) => index_constant(rw, k, before),
    }
}

/// 有符号循环的静态迭代次数
pub(super) fn trips(rw: &RuleRewriter<'_, '_>, lb: Ofr, ub: Ofr, step: Ofr) -> Option<u128> {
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

/// `v` 由可以并进使用者的 `tensor.cast`（源更静态）得来时，cast 的源（MLIR 的 `canFoldIntoConsumerOp`）
pub(super) fn consumer_cast_source(rw: &RuleRewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let c = rw.ssa().value(v).defining::<tensor::CastOp>()?;
    preserves_static_information(rw.ctx(), c.dest, rw.ty_of(c.source)).then_some(c.source)
}
