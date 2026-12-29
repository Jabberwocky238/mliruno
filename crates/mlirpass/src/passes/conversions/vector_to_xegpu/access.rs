//! `vector.gather` / `scatter` / `load` / `store` → xegpu（MLIR `GatherLowering` / `ScatterLowering` / `LoadLowering` / `StoreLowering`）

use mlirformat::Shaped;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Attr, Context};
use mlirformat::dialects::{arith, vector, xegpu};

use super::{as_ofr, index_ptr, memref_meta, nd_desc, split_mixed, store_load_ok, tensor_desc, to_target_rank};
use crate::{Rewriter, Rule};

fn is_memref(ctx: &Context, t: Ty) -> bool {
    Shaped::memref(t, ctx).is_some()
}

/// gather / scatter 的逐元素偏移（MLIR `computeOffsets(.., GatherOp/ScatterOp ..)`）
fn gather_offsets(rw: &mut Rewriter<'_, '_>, offsets: &[ValueId], indices: ValueId, strides: &[ValueId], base: ValueId, before: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let mut base = base;
    for (i, &o) in offsets.iter().enumerate() {
        let c = rw.create_value(&arith::MulI { lhs: o, rhs: strides[i], result: Ty::INDEX, ..Default::default() }, before);
        base = rw.create_value(&arith::AddI { lhs: base, rhs: c, result: Ty::INDEX, ..Default::default() }, before);
    }
    let it = rw.ty_of(indices);
    let shape = Shaped::dims_of(it, ctx)?;
    let it_h = it;
    let sv = rw.create_value(&vector::BroadcastOp { source: *strides.last()?, vector: it_h, ..Default::default() }, before);
    let strided = rw.create_value(&arith::MulI { lhs: sv, rhs: indices, result: it_h, ..Default::default() }, before);
    let full = ctx.vector(&shape, Ty::INDEX);
    let full_h = full;
    let bv = rw.create_value(&vector::BroadcastOp { source: base, vector: full_h, ..Default::default() }, before);
    Some(rw.create_value(&arith::AddI { lhs: bv, rhs: strided, result: full_h, ..Default::default() }, before))
}

pub(super) struct GatherLowering;

impl<'a> Rule<'a> for GatherLowering {
    type Root = vector::GatherOp;

    fn rewrite(&self, g: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !is_memref(ctx, rw.ty_of(g.base)) {
            return false;
        }
        let Some((strides, base)) = memref_meta(rw, g.base, op) else { return false };
        let Some(offsets) = gather_offsets(rw, &g.offsets, g.indices, &strides, base, op) else { return false };
        let ptr = index_ptr(rw, g.base, op);
        let value_ty = g.result;
        let l = rw.create_value(&xegpu::LoadGatherOp { source: ptr, offsets, mask: g.mask, value: value_ty, ..Default::default() }, op);
        let result_ty = g.result;
        let s = rw.create_value(&arith::Select { condition: g.mask, true_value: l, false_value: g.pass_thru, result: result_ty, ..Default::default() }, op);
        rw.replace(op, &[s]);
        true
    }
}

pub(super) struct ScatterLowering;

impl<'a> Rule<'a> for ScatterLowering {
    type Root = vector::ScatterOp;

    fn rewrite(&self, s: &vector::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !is_memref(ctx, rw.ty_of(s.base)) || !s.result.is_empty() {
            return false;
        }
        let Some((strides, base)) = memref_meta(rw, s.base, op) else { return false };
        let Some(offsets) = gather_offsets(rw, &s.offsets, s.indices, &strides, base, op) else { return false };
        let ptr = index_ptr(rw, s.base, op);
        rw.create(&xegpu::StoreScatterOp { value: s.value_to_store, dest: ptr, offsets, mask: s.mask, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// 块读写共用：降秩到向量的秩、建描述符，返回 (描述符, 偏移)
fn block_desc(rw: &mut Rewriter<'_, '_>, base: ValueId, indices: &[ValueId], vec_ty: Ty, op: OpId) -> Option<(ValueId, Vec<ValueId>, Attr)> {
    let ctx = rw.ctx();
    let shape = Shaped::dims_of(vec_ty, ctx)?;
    // 只有块指令有边界检查
    let boundary = shape.len() > 1;
    let offs: Vec<_> = indices.iter().map(|&v| as_ofr(rw, v)).collect();
    let (src, offs) = to_target_rank(rw, base, offs, shape.len(), op)?;
    let d = nd_desc(rw, tensor_desc(ctx, &shape, ctx.elem(vec_ty), boundary), src, op)?;
    let (offsets, const_offsets) = split_mixed(ctx, &offs);
    Some((d, offsets, const_offsets))
}

pub(super) struct LoadLowering;

impl<'a> Rule<'a> for LoadLowering {
    type Root = vector::LoadOp;

    fn rewrite(&self, l: &vector::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !store_load_ok(ctx, l.result, rw.ty_of(l.base)) {
            return false;
        }
        let h1 = l.result.clone();
        let Some((d, offsets, const_offsets)) = block_desc(rw, l.base, &l.indices, h1, op) else { return false };
        let value_ty = l.result;
        let v = rw.create_value(&xegpu::LoadNdOp { tensor_desc: d, offsets, const_offsets, value: value_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

pub(super) struct StoreLowering;

impl<'a> Rule<'a> for StoreLowering {
    type Root = vector::StoreOp;

    fn rewrite(&self, s: &vector::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let vt = rw.ty_of(s.value_to_store);
        if !store_load_ok(ctx, vt, rw.ty_of(s.base)) {
            return false;
        }
        let Some((d, offsets, const_offsets)) = block_desc(rw, s.base, &s.indices, vt, op) else { return false };
        rw.create(&xegpu::StoreNdOp { value: s.value_to_store, tensor_desc: d, offsets, const_offsets, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}
