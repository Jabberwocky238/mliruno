//! amdgpu 方言的规范化规则（MLIR `AMDGPUOps.cpp` 的 `getCanonicalizationPatterns` 与 dma 描述符的 `fold`）。
//!
//! - `raw_buffer_load` / `raw_buffer_atomic_*`：静态可知越界的换成 0 常量（`RemoveStaticallyOobBufferLoads`）；
//!   `raw_buffer_store` 越界的删掉（`RemoveStaticallyOobBufferWrites`）；
//! - `lds_barrier` 紧跟着另一个 `lds_barrier` 时删掉自己；
//! - 相邻两个 `memory_counter_wait` 合成一个，各计数取小（`FuseMemoryCounterWaitOp`）；
//! - `gather_to_lds` 的源 / 目的是能并进使用者的 `memref.cast` 时用 cast 的源（`FoldGatherToLDSOfCast`）；
//! - `global_load_async_to_lds` 的遮罩是常量：假则删、真则去掉遮罩；
//! - `scaled_mfma` 的 scale 取自 `extract` 再 `insert` 的单个元素时，改成取连续 4 个、用 opsel 选（`PackScales`）；
//! - `make_dma_descriptor` / `make_gather_dma_descriptor`：常量的动态大小 / 步长换成静态的。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId};
use mlirformat::{Const, Shaped, Scalar};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{amdgpu, arith, vector};

use super::{Rewriter, Rule, RuleTable};
use crate::behaviors::fold::cast_foldable_into_consumer;

pub(super) fn register(t: &mut RuleTable) {
    t.add(OobLoad)
        .add(OobAtomicFadd)
        .add(OobAtomicFmax)
        .add(OobAtomicSmax)
        .add(OobAtomicUmin)
        .add(OobAtomicCmpswap)
        .add(OobStore)
        .add(EraseRedundantLdsBarrier)
        .add(FuseMemoryCounterWait)
        .add(FoldGatherToLdsOfCast)
        .add(GlobalLoadAsyncConstantMask)
        .add(PackScales)
        .add(FoldDmaDescriptor)
        .add(FoldGatherDmaDescriptor);
}

/// i32 常量（MLIR `getConstantUint32`）
fn uint32(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    if Shaped::int_width_of(ssa.value(v).ty(), ctx).map(|x| x.0) != Some(32) {
        return None;
    }
    let c = ssa.value(v).defining::<arith::Constant>()?;
    let k = ctx.attr_data(c.value).as_i64()?;
    Some(i64::from(k as u32))
}

/// 缓冲访问静态可知越界（MLIR `staticallyOutOfBounds`）
fn out_of_bounds(ssa: &StaticSingleAssignment<'_>, memref: ValueId, indices: &[ValueId], bounds_check: Option<Attr>, index_offset: Option<Attr>, sgpr: Option<ValueId>) -> bool {
    let ctx = ssa.ctx();
    if matches!(bounds_check.map(|x| ctx.attr_data(x)), Some(AttrData::Bool(false))) {
        return false;
    }
    let ty = ssa.value(memref).ty();
    let Some(m) = Shaped::memref(ty, ctx) else { return false };
    let Some(shape) = Shaped::dims_of(ty, ctx) else { return false };
    if shape.contains(&Shaped::DYNAMIC) {
        return false;
    }
    let Some((strides, offset)) = m.strides_and_offset() else { return false };
    let mut result = offset + index_offset.and_then(|a| ctx.attr_data(a).as_i64()).map_or(0, |v| v as i64);
    if let Some(s) = sgpr {
        let Some(k) = uint32(ssa, s) else { return false };
        result += k;
    }
    if strides.len() != indices.len() {
        return false;
    }
    for (&st, &i) in strides.iter().zip(indices) {
        let Some(k) = uint32(ssa, i) else { return false };
        result += st * k;
    }
    if result > i64::from(u32::MAX) {
        return false;
    }
    result >= shape.iter().product::<i64>()
}

/// 换成 0 常量
fn zero(rw: &mut Rewriter<'_, '_>, op: OpId, ty: Ty) -> bool {
    let ctx = rw.ctx();
    let Some(z) = Scalar::zero(ctx, ctx.elem(ty)) else { return false };
    let value = if Shaped::dims_of(ty, ctx).is_some() { Const::splat(z, ty.clone()).into_attr(ctx) } else { Const { ty: ty.clone(), values: alloc::vec![z], elements: false }.into_attr(ctx) };
    rw.replace_with(op, &arith::Constant { value, result: ty, ..Default::default() })
}

struct OobLoad;

impl<'a> Rule<'a> for OobLoad {
    type Root = amdgpu::RawBufferLoadOp;

    fn rewrite(&self, l: &amdgpu::RawBufferLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h6 = l.value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h6)
    }
}

struct OobAtomicFadd;

impl<'a> Rule<'a> for OobAtomicFadd {
    type Root = amdgpu::RawBufferAtomicFaddOp;

    fn rewrite(&self, l: &amdgpu::RawBufferAtomicFaddOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h5 = l.old_value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h5)
    }
}

struct OobAtomicFmax;

impl<'a> Rule<'a> for OobAtomicFmax {
    type Root = amdgpu::RawBufferAtomicFmaxOp;

    fn rewrite(&self, l: &amdgpu::RawBufferAtomicFmaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h4 = l.old_value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h4)
    }
}

struct OobAtomicSmax;

impl<'a> Rule<'a> for OobAtomicSmax {
    type Root = amdgpu::RawBufferAtomicSmaxOp;

    fn rewrite(&self, l: &amdgpu::RawBufferAtomicSmaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h3 = l.old_value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h3)
    }
}

struct OobAtomicUmin;

impl<'a> Rule<'a> for OobAtomicUmin {
    type Root = amdgpu::RawBufferAtomicUminOp;

    fn rewrite(&self, l: &amdgpu::RawBufferAtomicUminOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h2 = l.old_value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h2)
    }
}

struct OobAtomicCmpswap;

impl<'a> Rule<'a> for OobAtomicCmpswap {
    type Root = amdgpu::RawBufferAtomicCmpswapOp;

    fn rewrite(&self, l: &amdgpu::RawBufferAtomicCmpswapOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let h1 = l.value.clone();
        out_of_bounds(rw.ssa(), l.memref, &l.indices, l.bounds_check.as_ref(), l.index_offset.as_ref(), l.sgpr_offset) && zero(rw, op, h1)
    }
}

struct OobStore;

impl<'a> Rule<'a> for OobStore {
    type Root = amdgpu::RawBufferStoreOp;

    fn rewrite(&self, s: &amdgpu::RawBufferStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !out_of_bounds(rw.ssa(), s.memref, &s.indices, s.bounds_check.as_ref(), s.index_offset.as_ref(), s.sgpr_offset) {
            return false;
        }
        rw.erase(op);
        true
    }
}

struct EraseRedundantLdsBarrier;

impl<'a> Rule<'a> for EraseRedundantLdsBarrier {
    type Root = amdgpu::LDSBarrierOp;

    fn rewrite(&self, _: &amdgpu::LDSBarrierOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().op(op).next().is_some_and(|n| rw.ssa().op(n).is::<amdgpu::LDSBarrierOp>()) {
            return false;
        }
        rw.erase(op);
        true
    }
}

struct FuseMemoryCounterWait;

impl<'a> Rule<'a> for FuseMemoryCounterWait {
    type Root = amdgpu::MemoryCounterWaitOp;

    fn rewrite(&self, w: &amdgpu::MemoryCounterWaitOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(next) = rw.ssa().op(op).next() else { return false };
        let Some(n) = rw.ssa().op(next).get::<amdgpu::MemoryCounterWaitOp>() else { return false };
        let pick = |a: &Option<Attr>, b: &Option<Attr>| -> Option<Attr> {
            match (a, b) {
                (Some(x), Some(y)) => {
                    let (p, q) = (ctx.attr_data(*x).as_i64()?, ctx.attr_data(*y).as_i64()?);
                    Some(if q < p { y.clone() } else { x.clone() })
                }
                (Some(x), None) => Some(x.clone()),
                (None, y) => y.clone(),
            }
        };
        let fused = amdgpu::MemoryCounterWaitOp {
            load: pick(&w.load, &n.load),
            store: pick(&w.store, &n.store),
            ds: pick(&w.ds, &n.ds),
            exp: pick(&w.exp, &n.exp),
            tensor: pick(&w.tensor, &n.tensor),
            ..w.clone()
        };
        rw.update(op, &fused);
        rw.erase(next);
        true
    }
}

struct FoldGatherToLdsOfCast;

impl<'a> Rule<'a> for FoldGatherToLdsOfCast {
    type Root = amdgpu::GatherToLDSOp;

    fn rewrite(&self, g: &amdgpu::GatherToLDSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = cast_foldable_into_consumer(rw.ssa(), g.src);
        let dst = cast_foldable_into_consumer(rw.ssa(), g.dst);
        if src.is_none() && dst.is_none() {
            return false;
        }
        rw.update(op, &amdgpu::GatherToLDSOp { src: src.unwrap_or(g.src), dst: dst.unwrap_or(g.dst), ..g.clone() })
    }
}

struct GlobalLoadAsyncConstantMask;

impl<'a> Rule<'a> for GlobalLoadAsyncConstantMask {
    type Root = amdgpu::GlobalLoadAsyncToLDSOp;

    fn rewrite(&self, g: &amdgpu::GlobalLoadAsyncToLDSOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(m) = g.mask else { return false };
        let Some(k) = rw.ssa().value(m).defining::<arith::Constant>().and_then(|c| ctx.attr_data(c.value).as_i64().or_else(|| matches!(ctx.attr_data(c.value), AttrData::Bool(true)).then_some(1)).or_else(|| matches!(ctx.attr_data(c.value), AttrData::Bool(false)).then_some(0))) else { return false };
        if k == 0 {
            rw.erase(op);
            return true;
        }
        rw.update(op, &amdgpu::GlobalLoadAsyncToLDSOp { mask: None, ..g.clone() })
    }
}

/// scale 操作数（第 3、4 个）改成从源向量连续取 4 个，opsel 选其中一个（MLIR `PackScales`）
struct PackScales;

impl<'a> Rule<'a> for PackScales {
    type Root = amdgpu::ScaledMFMAOp;

    fn rewrite(&self, m: &amdgpu::ScaledMFMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut new = m.clone();
        for which in [0, 1] {
            let operand = if which == 0 { m.scales_a } else { m.scales_b };
            let ssa = rw.ssa();
            let Some(ins) = ssa.value(operand).defining::<vector::InsertOp>() else { return false };
            if Shaped::dims_of(ssa.value(ins.value_to_store).ty(), ctx).is_some() {
                return false;
            }
            let Some(ext) = ssa.value(ins.value_to_store).defining::<vector::ExtractOp>() else { return false };
            let src = ext.source;
            let src_ty = ssa.value(src).ty();
            let Some(shape) = Shaped::dims_of(src_ty, ctx) else { return false };
            if shape.contains(&Shaped::DYNAMIC) {
                return false;
            }
            let n: i64 = shape.iter().product();
            if n < 4 {
                return false;
            }
            let Some(pos) = Const::ints_of(ctx, ext.static_position) else { return false };
            // 行主序线性化
            let mut idx = 0;
            let mut stride = 1;
            for (d, &p) in shape.iter().zip(&pos).rev() {
                idx += p * stride;
                stride *= d;
            }
            let mut offset = idx - idx % 4;
            let mut opsel = idx - offset;
            if n - offset < 4 {
                opsel = 4 - (n - idx);
                offset = n - 4;
            }
            let elem = ctx.elem(src_ty);
            let result_ty = ctx.vector(&[n], elem.clone());
            let flat = rw.create_value(&vector::ShapeCastOp { source: src, result: result_ty, ..Default::default() }, op);
            let slice = vector::ExtractStridedSliceOp {
                source: flat,
                offsets: ctx.int_array(&[offset]),
                sizes: ctx.int_array(&[4]),
                strides: ctx.int_array(&[1]),
                result: ctx.vector(&[4], elem),
                ..Default::default()
            };
            let v = rw.create_value(&slice, op);
            let sel = ctx.integer(i128::from(opsel), Ty::I32);
            if which == 0 {
                new.scales_a = v;
                new.scales_idx_a = sel;
            } else {
                new.scales_b = v;
                new.scales_idx_b = sel;
            }
        }
        rw.update(op, &new)
    }
}

/// 常量的动态值换成静态的（大小、步长要求非负非零；MLIR `foldDynamicIndexList`）；有改动时返回新的一组
fn fold_list(rw: &Rewriter<'_, '_>, statics: Attr, dynamic: &[ValueId]) -> Option<(Vec<ValueId>, Attr)> {
    let ctx = rw.ctx();
    let mut st = Const::ints_of(ctx, statics)?;
    let mut d = dynamic.iter();
    let mut keep = Vec::new();
    let mut changed = false;
    for s in &mut st {
        if *s != Shaped::DYNAMIC {
            continue;
        }
        let &v = d.next()?;
        match rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)) {
            Some(k) if k > 0 => {
                *s = k;
                changed = true;
            }
            _ => keep.push(v),
        }
    }
    changed.then(|| (keep, ctx.dense_i64(&st)))
}

struct FoldDmaDescriptor;

impl<'a> Rule<'a> for FoldDmaDescriptor {
    type Root = amdgpu::MakeDmaDescriptorOp;

    fn rewrite(&self, m: &amdgpu::MakeDmaDescriptorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let gs = fold_list(rw, m.global_static_sizes, &m.global_dynamic_sizes);
        let gt = fold_list(rw, m.global_static_strides, &m.global_dynamic_strides);
        let ss = fold_list(rw, m.shared_static_sizes, &m.shared_dynamic_sizes);
        if gs.is_none() && gt.is_none() && ss.is_none() {
            return false;
        }
        let mut n = m.clone();
        if let Some((d, s)) = gs {
            (n.global_dynamic_sizes, n.global_static_sizes) = (d, s);
        }
        if let Some((d, s)) = gt {
            (n.global_dynamic_strides, n.global_static_strides) = (d, s);
        }
        if let Some((d, s)) = ss {
            (n.shared_dynamic_sizes, n.shared_static_sizes) = (d, s);
        }
        rw.update(op, &n)
    }
}

struct FoldGatherDmaDescriptor;

impl<'a> Rule<'a> for FoldGatherDmaDescriptor {
    type Root = amdgpu::MakeGatherDmaDescriptorOp;

    fn rewrite(&self, m: &amdgpu::MakeGatherDmaDescriptorOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let gs = fold_list(rw, m.global_static_sizes, &m.global_dynamic_sizes);
        let gt = fold_list(rw, m.global_static_strides, &m.global_dynamic_strides);
        let ss = fold_list(rw, m.shared_static_sizes, &m.shared_dynamic_sizes);
        if gs.is_none() && gt.is_none() && ss.is_none() {
            return false;
        }
        let mut n = m.clone();
        if let Some((d, s)) = gs {
            (n.global_dynamic_sizes, n.global_static_sizes) = (d, s);
        }
        if let Some((d, s)) = gt {
            (n.global_dynamic_strides, n.global_static_strides) = (d, s);
        }
        if let Some((d, s)) = ss {
            (n.shared_dynamic_sizes, n.shared_static_sizes) = (d, s);
        }
        rw.update(op, &n)
    }
}
