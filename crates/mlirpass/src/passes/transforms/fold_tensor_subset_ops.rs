//! `FoldTensorSubsetOps`：把张量的切片 op 折进相邻的切片 / 向量读写（MLIR 的 `-fold-tensor-subset-ops`，
//! `FoldTensorSubsetOps.cpp`）：
//!
//! - `extract_slice(extract_slice(x))` 合成一个；`insert_slice(insert_slice(v, ..), d)` 尺寸对得上时合成一个；
//! - `vector.transfer_read` 读 `extract_slice` 的结果时改读源；`insert_slice` 插入整块写出的 `vector.transfer_write`
//!   结果时改直接写到目标里。读写都不能有越界维、不能带 mask，切片步长都为 1。
//!
//! 偏移按 `源偏移 + 偏移 × 源步长` 合成（上游 `mergeOffsetsSizesAndStrides` / `resolveIndicesIntoOpWithOffsetsAndStrides`），
//! 下标同理，降掉的维取偏移。同上游用贪心驱动（折叠、自底向上）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap, ApInt, Const, Shaped};
use mlirformat::dialects::{arith, tensor, vector};
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::passes::affine_apply::{ComposedApply, Ofr};
use crate::passes::memref_view::SubViewParts;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 折叠张量切片
#[derive(Default)]
pub struct FoldTensorSubsetOps;

impl FoldTensorSubsetOps {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for FoldTensorSubsetOps {
    fn name(&self) -> &str {
        "fold-tensor-subset-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut d = Canonicalize::new().top_down(false);
        let mut t = RuleTable::new();
        t.add(TransferReadOfExtractSlice).add(InsertSliceOfTransferWrite).add(MergeConsecutiveExtractSlice).add(InsertSliceOfInsertSlice);
        *d.rules_mut() = t;
        d.run(cx, ssa, op, exec)
    }
}

fn extract_parts(ssa: &StaticSingleAssignment<'_>, x: &tensor::ExtractSliceOp) -> SubViewParts {
    let ctx = ssa.ctx();
    SubViewParts::new(ctx, Ofr::mixed_attr(ctx, x.static_offsets, &x.offsets), Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes), Ofr::mixed_attr(ctx, x.static_strides, &x.strides), x.result)
}

fn insert_parts(ssa: &StaticSingleAssignment<'_>, x: &tensor::InsertSliceOp) -> SubViewParts {
    let ctx = ssa.ctx();
    SubViewParts::new(ctx, Ofr::mixed_attr(ctx, x.static_offsets, &x.offsets), Ofr::mixed_attr(ctx, x.static_sizes, &x.sizes), Ofr::mixed_attr(ctx, x.static_strides, &x.strides), ssa.value(x.source).ty())
}

/// 合成偏移、尺寸、步长：`producer` 里取 `consumer` 那一段（上游 `mergeOffsetsSizesAndStrides`）
fn merge(ctx: &Context, b: &mut ComposedApply<'_, '_, '_>, producer: &SubViewParts, consumer: &SubViewParts, dropped: &[usize]) -> Option<(Vec<Ofr>, Vec<Ofr>, Vec<Ofr>)> {
    let (s0, s1, s2) = (AffineExpr::Sym(0), AffineExpr::Sym(1), AffineExpr::Sym(2));
    let offset_map = AffineMap { dims: 0, syms: 3, results: alloc::vec![s0.clone().mul(s1.clone()).add(s2)] };
    let stride_map = AffineMap { dims: 0, syms: 2, results: alloc::vec![s0.mul(s1)] };
    let n = producer.offsets.len();
    let (mut offsets, mut sizes, mut strides) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    let mut j = 0;
    for i in 0..n {
        if dropped.contains(&i) {
            offsets.push(producer.offsets[i]);
            sizes.push(producer.sizes[i]);
            strides.push(producer.strides[i]);
            continue;
        }
        let (co, cs, ct) = (*consumer.offsets.get(j)?, *consumer.sizes.get(j)?, *consumer.strides.get(j)?);
        offsets.push(b.apply(ctx, &offset_map, &[co, producer.strides[i], producer.offsets[i]]));
        sizes.push(cs);
        strides.push(b.apply(ctx, &stride_map, &[ct, producer.strides[i]]));
        j += 1;
    }
    Some((offsets, sizes, strides))
}

/// 读写的下标折过切片：`偏移 + 下标 × 步长`，降掉的维取偏移（上游 `resolveIndicesIntoOpWithOffsetsAndStrides`）
fn resolve(ctx: &Context, b: &mut ComposedApply<'_, '_, '_>, parts: &SubViewParts, dropped: &[usize], indices: &[ValueId], before: OpId) -> Option<Vec<ValueId>> {
    let map = AffineMap { dims: 0, syms: 3, results: alloc::vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1).mul(AffineExpr::Sym(2)))] };
    let mut out = Vec::with_capacity(parts.offsets.len());
    let mut j = 0;
    for i in 0..parts.offsets.len() {
        let x = if dropped.contains(&i) {
            parts.offsets[i]
        } else {
            let idx = *indices.get(j)?;
            j += 1;
            b.apply(ctx, &map, &[parts.offsets[i], Ofr::V(idx), parts.strides[i]])
        };
        out.push(match x {
            Ofr::V(v) => v,
            Ofr::C(k) => {
                let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
                let c = b.rw().create(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, before);
                b.rw().ssa().op(c).results()[0]
            }
        });
    }
    Some(out)
}

/// 映射的维扩到 `rank` 维，原来的第 k 维成为第 k 个没降掉的维（上游 `expandDimsToRank`）
fn expand_map(ctx: &Context, map: Attr, rank: usize, dropped: &[usize]) -> Option<Attr> {
    let m = AffineMap::of(map, ctx)?;
    let kept: Vec<AffineExpr> = (0..rank).filter(|d| !dropped.contains(d)).map(|d| AffineExpr::Dim(d as u32)).collect();
    let proj = AffineMap { dims: rank as u32, syms: 0, results: kept };
    Some(m.compose(&proj).attr(ctx))
}

/// 读写没有越界维（`in_bounds` 都为真）
fn all_in_bounds(ctx: &Context, a: Attr) -> bool {
    match ctx.attr_data(a) {
        AttrData::Array(xs) => xs.iter().all(|x| matches!(ctx.attr_data(*x), AttrData::Bool(true))),
        _ => false,
    }
}

fn unit_strides(p: &SubViewParts) -> bool {
    p.strides.iter().all(|s| *s == Ofr::C(1))
}

struct TransferReadOfExtractSlice;

impl<'a> Rule<'a> for TransferReadOfExtractSlice {
    type Root = vector::TransferReadOp;

    fn rewrite(&self, r: &vector::TransferReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(ext) = rw.ssa().value(r.base).defining::<tensor::ExtractSliceOp>() else { return false };
        let parts = extract_parts(rw.ssa(), &ext);
        if !all_in_bounds(ctx, r.in_bounds) || !r.mask.is_empty() || !unit_strides(&parts) {
            return false;
        }
        let dropped = parts.dropped_dims();
        let rank = parts.offsets.len();
        let Some(map) = expand_map(ctx, r.permutation_map, rank, &dropped) else { return false };
        let mut b = ComposedApply::new(rw, op);
        let Some(indices) = resolve(ctx, &mut b, &parts, &dropped, &r.indices, op) else { return false };
        let new = vector::TransferReadOp { base: ext.source, indices, permutation_map: map, ..r.clone() };
        b.rw().replace_with(op, &new)
    }
}

struct InsertSliceOfTransferWrite;

impl<'a> Rule<'a> for InsertSliceOfTransferWrite {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, x: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(w) = rw.ssa().value(x.source).defining::<vector::TransferWriteOp>() else { return false };
        let parts = insert_parts(rw.ssa(), x);
        if !all_in_bounds(ctx, w.in_bounds) || !w.mask.is_empty() || !unit_strides(&parts) {
            return false;
        }
        // 写满了整个张量（静态形状且与向量同形）
        let tensor_shape = Shaped::dims_of(rw.ssa().value(w.base).ty(), ctx);
        let vec_shape = Shaped::dims_of(rw.ssa().value(w.value_to_store).ty(), ctx);
        if tensor_shape.is_none() || tensor_shape.as_ref().is_some_and(|s| s.contains(&i64::MIN)) || tensor_shape != vec_shape {
            return false;
        }
        let dropped = parts.dropped_dims();
        let rank = parts.offsets.len();
        let Some(map) = expand_map(ctx, w.permutation_map, rank, &dropped) else { return false };
        let mut b = ComposedApply::new(rw, op);
        let Some(indices) = resolve(ctx, &mut b, &parts, &dropped, &w.indices, op) else { return false };
        let dest_ty = b.rw().ssa().value(x.dest).ty();
        let new = vector::TransferWriteOp { value_to_store: w.value_to_store, base: x.dest, indices, mask: Vec::new(), permutation_map: map, in_bounds: w.in_bounds.clone(), result: alloc::vec![dest_ty], ..Default::default() };
        b.rw().replace_with(op, &new)
    }
}

struct MergeConsecutiveExtractSlice;

impl<'a> Rule<'a> for MergeConsecutiveExtractSlice {
    type Root = tensor::ExtractSliceOp;

    fn rewrite(&self, x: &tensor::ExtractSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(prev) = rw.ssa().value(x.source).defining::<tensor::ExtractSliceOp>() else { return false };
        let (p, c) = (extract_parts(rw.ssa(), &prev), extract_parts(rw.ssa(), x));
        let dropped = p.dropped_dims();
        let mut b = ComposedApply::new(rw, op);
        let Some((offsets, sizes, strides)) = merge(ctx, &mut b, &p, &c, &dropped) else { return false };
        let (offsets, static_offsets) = Ofr::split(ctx, &offsets);
        let (sizes, static_sizes) = Ofr::split(ctx, &sizes);
        let (strides, static_strides) = Ofr::split(ctx, &strides);
        let new = tensor::ExtractSliceOp { source: prev.source, offsets, sizes, strides, static_offsets, static_sizes, static_strides, result: x.result.clone(), ..Default::default() };
        b.rw().replace_with(op, &new)
    }
}

struct InsertSliceOfInsertSlice;

impl<'a> Rule<'a> for InsertSliceOfInsertSlice {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, x: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(src) = rw.ssa().value(x.source).defining::<tensor::InsertSliceOp>() else { return false };
        let (outer, inner) = (insert_parts(rw.ssa(), x), insert_parts(rw.ssa(), &src));
        let dropped = outer.dropped_dims();
        // 尺寸要对得上，否则得拷贝
        let mut k = 0;
        for d in 0..outer.sizes.len() {
            if dropped.contains(&d) {
                continue;
            }
            if inner.sizes.get(k) != Some(&outer.sizes[d]) {
                return false;
            }
            k += 1;
        }
        let mut b = ComposedApply::new(rw, op);
        let Some((offsets, sizes, strides)) = merge(ctx, &mut b, &outer, &inner, &dropped) else { return false };
        let (offsets, static_offsets) = Ofr::split(ctx, &offsets);
        let (sizes, static_sizes) = Ofr::split(ctx, &sizes);
        let (strides, static_strides) = Ofr::split(ctx, &strides);
        let new = tensor::InsertSliceOp { source: src.source, dest: x.dest, offsets, sizes, strides, static_offsets, static_sizes, static_strides, result: x.result.clone(), ..Default::default() };
        b.rw().replace_with(op, &new)
    }
}
