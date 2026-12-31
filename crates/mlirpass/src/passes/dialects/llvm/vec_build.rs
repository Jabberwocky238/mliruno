//! 建向量值的公用小件：循环 / SLP 向量化、常量除法改写与 SROA 等都用。

use crate::consts::CtxBuild;
use mlircontext::{AttrData, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::Shaped;
use mlirformat::dialects::llvm;

use crate::rewriter::{Listen, Rewriter};

/// `ty` 型整数常量（按无符号的位给）
pub(super) fn int_const<L: Listen>(rw: &mut Rewriter<'_, '_, L>, ty: Ty, v: i64, at: At) -> ValueId {
    let value = rw.ctx().attr(AttrData::int(v as i128, Some(ty)));
    rw.new_value(&llvm::ConstantOp { value, res: ty, ..Default::default() }, at)
}

/// 指针 `p` 加 `d` 字节
pub(super) fn byte_gep<L: Listen>(rw: &mut Rewriter<'_, '_, L>, p: ValueId, d: i64, at: At) -> ValueId {
    if d == 0 {
        return p;
    }
    let (ctx, res) = (rw.ctx(), rw.ty_of(p));
    let g = llvm::GEPOp { base: p, raw_constant_indices: ctx.dense_array(32, &[d]), elem_type: ctx.attr(AttrData::Type(Ty::I8)), res, ..Default::default() };
    rw.new_value(&g, at)
}

/// 标量整数类型的位宽（1..=128）
pub(super) fn width_128(ctx: &Context, t: Ty) -> Option<u32> {
    match ctx.ty_data(t) {
        TypeData::Integer { width, .. } if (1..=128).contains(width) => Some(*width),
        _ => None,
    }
}

/// 标量 `s` 铺满 `vt` 的各道（insertelement 进第 0 道再 shufflevector 全取第 0 道）
pub(super) fn splat<L: Listen>(rw: &mut Rewriter<'_, '_, L>, s: ValueId, vt: Ty, at: At) -> ValueId {
    let ctx = rw.ctx();
    if Shaped::fixed_vector(vt, ctx).is_none() {
        return s;
    }
    let p = rw.new_value(&llvm::PoisonOp { res: vt, ..Default::default() }, at);
    let zero = int_const(rw, Ty::I64, 0, at);
    let v = rw.new_value(&llvm::InsertElementOp { vector: p, value: s, position: zero, res: vt, ..Default::default() }, at);
    let n = lanes_of(ctx, vt);
    let mask = AttrData::DenseArray { elem: Ty::I32, values: (0..n).map(|_| 0).collect() };
    rw.new_value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask: ctx.attr(mask), res: vt, ..Default::default() }, at)
}

/// `vector<N x T>` 的 N
pub(super) fn lanes_of(ctx: &Context, vt: Ty) -> u64 {
    Shaped::fixed_vector(vt, ctx).map_or(1, |(n, _)| n)
}
