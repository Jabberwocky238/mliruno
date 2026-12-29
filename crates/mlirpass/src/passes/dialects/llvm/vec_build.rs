//! 建向量值的公用小件：循环 / SLP 向量化与常量除法改写都用。

use mlircontext::{Attr, AttrData, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::llvm;

use crate::passes::conversions::Build;

/// `ty` 型整数常量（按无符号的位给）
pub(super) fn int_const(b: &mut Build<'_, '_>, ty: Ty, v: i64, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v as i128, Some(ty.clone()))), res: ty, ..Default::default() }, at)
}

/// 标量 `s` 铺满 `vt` 的各道（insertelement 进第 0 道再 shufflevector 全取第 0 道）
pub(super) fn splat(b: &mut Build<'_, '_>, s: ValueId, vt: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    if crate::layout::fixed_vector(ctx, vt).is_none() {
        return s;
    }
    let h_res = vt;
    let p = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
    let zero = int_const(b, Ty::I64, 0, at);
    let h_res = vt;
    let v = b.value(&llvm::InsertElementOp { vector: p, value: s, position: zero, res: h_res, ..Default::default() }, at);
    let n = lanes_of(ctx, vt);
    let mask = AttrData::DenseArray { elem: Ty::I32, values: (0..n).map(|_| 0).collect() };
    b.value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask: ctx.attr(mask), res: vt, ..Default::default() }, at)
}

/// `vector<N x T>` 的 N
pub(super) fn lanes_of(ctx: &Context, vt: Ty) -> u64 {
    crate::layout::fixed_vector(ctx, vt).map_or(1, |(n, _)| n)
}
