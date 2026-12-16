//! tensor 方言的规范化规则（MLIR `TensorOps.cpp`）：`tensor.cast` 连用合并；切片 op 把常量偏移 / 大小 / 步长
//! 并进静态数组（`OpWithOffsetSizesAndStridesConstantArgumentFolder`、`InsertSliceOpConstantArgumentFolder`）

use crate::alias::MemEffects;
use alloc::vec::Vec;

use mlircontext::{Const, IntoStatic, OpId, ShapedType, TensorType, Type, ValueId};
use mlirformat::dialects::{arith, tensor};
use mlirformat::{At, Mapping};

use super::super::region_branch::Bound;
use super::bounds::{DYNAMIC, bound_int, fold_constants, mixed, preserves_static_information, split, tensor_like, tensor_shape};
use super::{Rewriter, Rule, RuleTable};

/// `tensor.empty` 的规范化规则（MLIR `EmptyOp::getCanonicalizationPatterns`）
pub(super) fn register_empty(t: &mut RuleTable) {
    t.add(FoldEmptyTensorWithCastOp);
    t.add(FoldEmptyTensorWithDimOp);
    t.add(ReplaceEmptyTensorStaticShapeDims);
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(ChainedTensorBitcast);
    t.add(ChainedTensorCast);
    t.add(TensorCastExtractSlice);
    t.add(SingleInputConcatOp);
    t.add(InferConcatOperandTypes);
    t.add(InferConcatResultType);
    t.add(DimOfCastOp);
    t.add(DimOfDestStyleOp);
    t.add(DimOfReshapeOp);
    t.add(ExtractFromTensorCast);
    t.add(ExtractFromTensorGenerate);
    t.add(StaticTensorGenerate);
    t.add(ExtractElementFromIndexCast);
    t.add(FoldEmptyTensorWithCastOp);
    t.add(FoldEmptyTensorWithDimOp);
    t.add(ReplaceEmptyTensorStaticShapeDims);
    t.add(ExtractSliceConstantArgumentFolder);
    t.add(ExtractSliceOpCastFolder);
    t.add(InsertSliceConstantArgumentFolder);
    t.add(InsertSliceOpCastFolder);
    t.add(InsertSliceOpSourceCastInserter);
    t.add(ParallelInsertSliceConstantArgumentFolder);
    t.add(ParallelInsertSliceOpCastFolder);
    t.add(ParallelInsertSliceOpSourceCastInserter);
}

/// 三列切片参数
struct Slice {
    offsets: Vec<Bound>,
    sizes: Vec<Bound>,
    strides: Vec<Bound>,
}

impl Slice {
    /// 常量并进静态数组；有改动时为真
    fn fold(&mut self, rw: &Rewriter<'_, '_>, stride_non_zero: bool) -> bool {
        let a = fold_constants(rw, &mut self.offsets, true, false);
        let b = fold_constants(rw, &mut self.sizes, true, false);
        let c = fold_constants(rw, &mut self.strides, false, stride_non_zero);
        a || b || c
    }

    /// 静态的切片落在形状 `shape` 之内（MLIR 的 `verifyInBoundsSlice`）
    fn in_bounds(&self, shape: &[i64]) -> bool {
        let st = |b: &Bound| match b {
            Bound::Index(i) => *i,
            Bound::Value(_) => DYNAMIC,
        };
        for (i, &dim) in shape.iter().enumerate() {
            let (Some(o), Some(s), Some(t)) = (self.offsets.get(i).map(st), self.sizes.get(i).map(st), self.strides.get(i).map(st)) else {
                continue;
            };
            if dim == DYNAMIC || o == DYNAMIC {
                continue;
            }
            if o >= dim {
                return false;
            }
            if s == DYNAMIC || t == DYNAMIC {
                continue;
            }
            let last = o + (s - 1) * t;
            if last >= dim {
                return false;
            }
        }
        true
    }

    /// 静态大小（动态的为 [`DYNAMIC`]）
    fn static_sizes(&self) -> Vec<i64> {
        self.sizes
            .iter()
            .map(|b| match b {
                Bound::Index(i) => *i,
                Bound::Value(_) => DYNAMIC,
            })
            .collect()
    }
}

/// `tensor.extract_slice` 的常量参数并进静态数组；结果类型变得更静态时再 cast 回原类型
struct ExtractSliceConstantArgumentFolder;

impl<'a> Rule<'a> for ExtractSliceConstantArgumentFolder {
    type Root = tensor::ExtractSliceOp;

    fn rewrite(&self, r: &tensor::ExtractSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let old = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        let mut s = Slice {
            offsets: old.offsets.clone(),
            sizes: old.sizes.clone(),
            strides: old.strides.clone(),
        };
        if !s.fold(rw, false) {
            return false;
        }
        let source_ty = rw.ssa().value(r.source).ty().clone().into_static();
        let Some(src_shape) = tensor_shape(&source_ty) else { return false };
        if !s.in_bounds(&src_shape) {
            return false;
        }
        // 结果类型：不降秩的推断类型，再按原来的降秩方式去掉维（MLIR 的 `SliceReturnTypeCanonicalizer`）
        let Some(old_shape) = tensor_shape(rw.ssa().interners().legacy_type(r.result)) else { return false };
        let dropped = dropped_dims(&old_shape, &old.sizes);
        let full = s.static_sizes();
        let shape: Vec<i64> = full.iter().zip(&dropped).filter(|(_, d)| !**d).map(|(x, _)| *x).collect();
        let Some(ty) = tensor_like(&source_ty, &shape, true) else { return false };

        let (offsets, static_offsets) = split(&s.offsets);
        let (sizes, static_sizes) = split(&s.sizes);
        let (strides, static_strides) = split(&s.strides);
        let n = rw.create(
            &tensor::ExtractSliceOp {
                source: r.source,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                result: rw.ssa().interners().legacy_ty(&ty),
                ..Default::default()
            },
            op,
        );
        let mut v = rw.ssa().op(n).result(0);
        if ty != rw.ssa().interners().legacy_type(r.result).clone() {
            v = rw.create_value(&tensor::CastOp { source: v, dest: r.result, ..Default::default() }, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// 插入切片的源类型：按大小推断、降到源的秩（去掉前面若干个大小为 1 的维；MLIR 的
/// `ExtractSliceOp::inferCanonicalRankReducedResultType`）
fn canonical_source_type(rank: usize, dest: &Type<'static>, sizes: &[i64]) -> Option<Type<'static>> {
    let mut diff = sizes.len().checked_sub(rank)?;
    if diff == 0 {
        return tensor_like(dest, sizes, true);
    }
    let shape: Vec<i64> = sizes
        .iter()
        .filter(|&&x| {
            if diff > 0 && x == 1 {
                diff -= 1;
                false
            } else {
                true
            }
        })
        .copied()
        .collect();
    tensor_like(dest, &shape, false)
}

/// `tensor.insert_slice` / `tensor.parallel_insert_slice` 共用：并好的切片参数与（必要时 cast 过的）源
fn fold_insert(rw: &mut Rewriter<'_, '_>, s: &mut Slice, source: ValueId, dest_ty: &Type<'static>, cast_before: OpId) -> Option<ValueId> {
    if !s.fold(rw, true) || !s.in_bounds(&tensor_shape(dest_ty)?) {
        return None;
    }
    let src_ty = rw.ssa().value(source).ty().clone().into_static();
    let rank = tensor_shape(&src_ty)?.len();
    let ty = canonical_source_type(rank, dest_ty, &s.static_sizes())?;
    Some(if ty != src_ty { rw.create_value(&tensor::CastOp { source, dest: rw.ssa().interners().legacy_ty(&ty), ..Default::default() }, cast_before) } else { source })
}

/// `tensor.insert_slice` 的常量参数并进静态数组
struct InsertSliceConstantArgumentFolder;

impl<'a> Rule<'a> for InsertSliceConstantArgumentFolder {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, r: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut s = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        let rty = rw.ssa().interners().legacy_type(r.result).clone();
        let Some(source) = fold_insert(rw, &mut s, r.source, &rty, op) else { return false };
        let (offsets, static_offsets) = split(&s.offsets);
        let (sizes, static_sizes) = split(&s.sizes);
        let (strides, static_strides) = split(&s.strides);
        let n = rw.create(
            &tensor::InsertSliceOp {
                source,
                dest: r.dest,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `tensor.parallel_insert_slice` 的常量参数并进静态数组（源要 cast 时 cast 放在 `scf.forall.in_parallel` 之前）
struct ParallelInsertSliceConstantArgumentFolder;

impl<'a> Rule<'a> for ParallelInsertSliceConstantArgumentFolder {
    type Root = tensor::ParallelInsertSliceOp;

    fn rewrite(&self, r: &tensor::ParallelInsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut s = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        let at = rw.ssa().op(op).parent_op().filter(|&p| rw.ssa().op(p).is::<mlirformat::dialects::scf::InParallelOp>()).unwrap_or(op);
        let dest_ty = rw.ssa().value(r.dest).ty().clone().into_static();
        let Some(source) = fold_insert(rw, &mut s, r.source, &dest_ty, at) else { return false };
        let (offsets, static_offsets) = split(&s.offsets);
        let (sizes, static_sizes) = split(&s.sizes);
        let (strides, static_strides) = split(&s.strides);
        rw.create(
            &tensor::ParallelInsertSliceOp {
                source,
                dest: r.dest,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                ..Default::default()
            },
            op,
        );
        rw.replace(op, &[]);
        true
    }
}

/// 两个 tensor 类型的形状合在一起（MLIR 的 `joinShapes`）；同一维两边静态大小不同则不存在
fn join_shapes(a: &[i64], b: &[i64]) -> Option<Vec<i64>> {
    if a.len() != b.len() {
        return None;
    }
    a.iter()
        .zip(b)
        .map(|(&x, &y)| match (x == DYNAMIC, y == DYNAMIC) {
            (true, _) => Some(y),
            (_, true) => Some(x),
            _ => (x == y).then_some(x),
        })
        .collect()
}

/// `tensor.empty` 的常量动态大小并进类型，再 cast 回原类型（MLIR 的 `ReplaceEmptyTensorStaticShapeDims`）
struct ReplaceEmptyTensorStaticShapeDims;

impl<'a> Rule<'a> for ReplaceEmptyTensorStaticShapeDims {
    type Root = tensor::EmptyOp;

    fn rewrite(&self, r: &tensor::EmptyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mut shape) = tensor_shape(rw.ssa().interners().legacy_type(r.result)) else { return false };
        let mut dynamic = Vec::new();
        let mut sizes = r.dynamic_sizes.iter();
        let mut changed = false;
        for d in shape.iter_mut().filter(|d| **d == DYNAMIC) {
            let Some(&v) = sizes.next() else { return false };
            match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
                Some(k) if k >= 0 => {
                    *d = k;
                    changed = true;
                }
                _ => dynamic.push(v),
            }
        }
        if !changed {
            return false;
        }
        let Some(ty) = tensor_like(rw.ssa().interners().legacy_type(r.result), &shape, true) else { return false };
        let n = rw.create(
            &tensor::EmptyOp {
                dynamic_sizes: dynamic,
                result: rw.ssa().interners().legacy_ty(&ty),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        let dest_ty = r.result;
        let v = rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 降秩切片去掉的维（MLIR 的 `getDroppedDims`）：从后往前对结果形状，只有静态的大小 1 可能被去掉
fn dropped_dims(reduced: &[i64], sizes: &[Bound]) -> Vec<bool> {
    let mut dropped = alloc::vec![false; sizes.len()];
    let mut pos = reduced.len();
    for (i, &b) in sizes.iter().enumerate().rev() {
        if pos == 0 {
            dropped[i] = true;
            continue;
        }
        if b != Bound::Index(1) || reduced[pos - 1] == 1 {
            pos -= 1;
            continue;
        }
        dropped[i] = true;
    }
    dropped
}

/// tensor 类型的形状：`Some(None)` 是无秩
fn ranked_or_not(t: &Type<'_>) -> Option<Option<Vec<i64>>> {
    TensorType::try_from(t).ok().map(|s| s.dims())
}

/// 两个 tensor 形状的合（MLIR 的 `joinShapes`）：无秩的让给另一个
fn join(a: &Option<Vec<i64>>, b: &Option<Vec<i64>>) -> Option<Option<Vec<i64>>> {
    match (a, b) {
        (None, x) | (x, None) => Some(x.clone()),
        (Some(x), Some(y)) => join_shapes(x, y).map(Some),
    }
}

/// `cast(cast(x))` 在不丢运行时检查时合成一个 cast（MLIR 的 `ChainedTensorCast`）
struct ChainedTensorCast;

impl<'a> Rule<'a> for ChainedTensorCast {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.source).defining::<tensor::CastOp>() else { return false };
        let src_ty = rw.ssa().value(inner.source).ty().clone().into_static();
        let (Some(src), Some(mid), Some(res)) = (ranked_or_not(&src_ty), ranked_or_not(rw.ssa().interners().legacy_type(inner.dest)), ranked_or_not(rw.ssa().interners().legacy_type(r.dest))) else {
            return false;
        };
        if src_ty.element_type() != rw.ssa().interners().legacy_type(inner.dest).element_type() || rw.ssa().interners().legacy_type(inner.dest).element_type() != rw.ssa().interners().legacy_type(r.dest).element_type() {
            return false;
        }
        let Some(first) = join(&src, &mid).and_then(|j| join(&j, &res)) else { return false };
        if join(&src, &res) != Some(first) {
            return false;
        }
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.dest));
        let v = rw.create_value(&tensor::CastOp { source: inner.source, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// `bitcast(bitcast(x))` → `bitcast(x)`（MLIR 的 `ChainedTensorBitcast`）
struct ChainedTensorBitcast;

impl<'a> Rule<'a> for ChainedTensorBitcast {
    type Root = tensor::BitcastOp;

    fn rewrite(&self, r: &tensor::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::BitcastOp>()) else {
            return false;
        };
        let n = rw.create(
            &tensor::BitcastOp {
                source: inner.source,
                dest: r.dest.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// 原形状 `original` 降到 `reduced` 时去掉的维（MLIR 的 `computeRankReductionMask`；`match_dynamic` 时动态维也算匹配，
/// 除非原大小是 1）
fn rank_reduction_mask(original: &[i64], reduced: &[i64], match_dynamic: bool) -> Option<Vec<bool>> {
    let mut at = 0;
    let mut dropped = Vec::with_capacity(original.len());
    for &d in original {
        if match_dynamic && d != 1 && reduced.get(at).is_some_and(|&r| r == DYNAMIC || d == DYNAMIC) {
            at += 1;
            dropped.push(false);
            continue;
        }
        if reduced.get(at) == Some(&d) {
            at += 1;
            dropped.push(false);
            continue;
        }
        if d != 1 {
            return None;
        }
        dropped.push(true);
    }
    (at == reduced.len()).then_some(dropped)
}

/// `cast(extract_slice)`：cast 只是让结果更静态时，把静态大小写进切片（MLIR 的 `TensorCastExtractSlice`）
struct TensorCastExtractSlice;

impl<'a> Rule<'a> for TensorCastExtractSlice {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(slice) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::ExtractSliceOp>()) else {
            return false;
        };
        let source_ty = rw.ssa().value(r.source).ty().clone().into_static();
        let (Some(res), Some(src)) = (tensor_shape(rw.ssa().interners().legacy_type(r.dest)), tensor_shape(&source_ty)) else {
            return false;
        };
        if !preserves_static_information(&source_ty, rw.ssa().interners().legacy_type(r.dest)) || res == src {
            return false;
        }
        let mut sizes = mixed(&slice.static_sizes, &slice.sizes);
        let statics = slice.static_sizes.ints().unwrap_or_default();
        let mask = tensor_shape(rw.ssa().interners().legacy_type(slice.result)).and_then(|reduced| rank_reduction_mask(&statics, &reduced, false));
        let mut k = 0;
        for (i, b) in sizes.iter_mut().enumerate() {
            if mask.as_ref().is_some_and(|m| m[i]) {
                continue;
            }
            let Some(&d) = res.get(k) else { return false };
            k += 1;
            if d != DYNAMIC {
                *b = Bound::Index(d);
            }
        }
        let (sizes, static_sizes) = split(&sizes);
        let n = rw.create(
            &tensor::ExtractSliceOp {
                source: slice.source,
                offsets: slice.offsets.clone(),
                sizes,
                strides: slice.strides.clone(),
                static_offsets: slice.static_offsets.clone(),
                static_sizes,
                static_strides: slice.static_strides.clone(),
                result: r.dest.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `dim(cast(x))` → `dim(x)`（MLIR 的 `DimOfCastOp`）
struct DimOfCastOp;

impl<'a> Rule<'a> for DimOfCastOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::CastOp>()) else {
            return false;
        };
        let n = rw.create(
            &tensor::DimOp {
                source: c.source,
                index: r.index,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `dim(op 的结果)` → `dim(对应的 init)`：目标风格 op（MLIR 的 `DimOfDestStyleOp`）
struct DimOfDestStyleOp;

impl<'a> Rule<'a> for DimOfDestStyleOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(init) = super::linalg::dps_init(rw, r.source) else { return false };
        rw.set_operand(op, 0, init);
        true
    }
}

/// `dim(reshape(x, %shape), i)` → `extract %shape[i]`（元素类型不是 index 时再 `arith.index_cast`；MLIR 的 `DimOfReshapeOp`）
struct DimOfReshapeOp;

impl<'a> Rule<'a> for DimOfReshapeOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(reshape) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::ReshapeOp>()) else {
            return false;
        };
        let elem = rw.ssa().value(reshape.shape).ty().element_type().clone().into_static();
        let e = rw.create(
            &tensor::ExtractOp {
                tensor: reshape.shape,
                indices: alloc::vec![r.index],
                result: rw.ssa().interners().legacy_ty(&elem),
                ..Default::default()
            },
            op,
        );
        let mut v = rw.ssa().op(e).result(0);
        if elem != rw.ssa().interners().legacy_type(r.result).clone() {
            let c = rw.create(
                &arith::IndexCast {
                    input: v,
                    out: rw.ssa().interners().legacy_type(r.result).clone(),
                    ..Default::default()
                },
                op,
            );
            v = rw.ssa().op(c).result(0);
        }
        rw.replace(op, &[v]);
        true
    }
}

/// `extract(cast(x))` → `extract(x)`，`x` 有秩时（MLIR 的 `ExtractFromTensorCast`）
struct ExtractFromTensorCast;

impl<'a> Rule<'a> for ExtractFromTensorCast {
    type Root = tensor::ExtractOp;

    fn rewrite(&self, r: &tensor::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.tensor).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::CastOp>()) else {
            return false;
        };
        if tensor_shape(rw.ssa().value(c.source).ty()).is_none() {
            return false;
        }
        let n = rw.create(
            &tensor::ExtractOp {
                tensor: c.source,
                indices: r.indices.clone(),
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `extract(index_cast(t))` → `index_cast(extract(t))`（MLIR 的 `ExtractElementFromIndexCast`）
struct ExtractElementFromIndexCast;

impl<'a> Rule<'a> for ExtractElementFromIndexCast {
    type Root = tensor::ExtractOp;

    fn rewrite(&self, r: &tensor::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.ssa().value(r.tensor).defining_op().and_then(|d| rw.ssa().op(d).get::<arith::IndexCast>()) else {
            return false;
        };
        let elem = rw.ssa().value(c.input).ty().element_type().clone().into_static();
        let e = rw.create(
            &tensor::ExtractOp {
                tensor: c.input,
                indices: r.indices.clone(),
                result: rw.ssa().interners().legacy_ty(&elem),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(e).result(0);
        let n = rw.create(
            &arith::IndexCast {
                input: v,
                out: rw.ssa().interners().legacy_type(r.result).clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `dim(empty(..), i)`，第 `i` 维动态：就是 empty 的那个动态大小（MLIR 的 `FoldEmptyTensorWithDimOp`）
struct FoldEmptyTensorWithDimOp;

impl<'a> Rule<'a> for FoldEmptyTensorWithDimOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(empty) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::EmptyOp>()) else {
            return false;
        };
        let (Some(i), Some(shape)) = (rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), r.index).and_then(|k| k.scalar_i64()), tensor_shape(rw.ssa().interners().legacy_type(empty.result))) else {
            return false;
        };
        let Some(i) = usize::try_from(i).ok().filter(|&i| i < shape.len() && shape[i] == DYNAMIC) else {
            return false;
        };
        let k = shape[..i].iter().filter(|&&d| d == DYNAMIC).count();
        let Some(&v) = empty.dynamic_sizes.get(k) else { return false };
        rw.replace(op, &[v]);
        true
    }
}

/// `cast(empty(..))`，cast 只让形状更静态：直接建结果类型的 empty（MLIR 的 `FoldEmptyTensorWithCastOp`）
struct FoldEmptyTensorWithCastOp;

impl<'a> Rule<'a> for FoldEmptyTensorWithCastOp {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let source_ty = rw.ssa().value(r.source).ty().clone().into_static();
        if !preserves_static_information(&source_ty, rw.ssa().interners().legacy_type(r.dest)) {
            return false;
        }
        let Some(empty) = rw.ssa().value(r.source).defining_op().and_then(|d| rw.ssa().op(d).get::<tensor::EmptyOp>()) else {
            return false;
        };
        let (Some(cur), Some(res)) = (tensor_shape(rw.ssa().interners().legacy_type(empty.result)), tensor_shape(rw.ssa().interners().legacy_type(r.dest))) else {
            return false;
        };
        if cur.len() != res.len() {
            return false;
        }
        let mut dynamic = empty.dynamic_sizes.iter();
        let mut sizes = Vec::new();
        let mut shape = Vec::with_capacity(res.len());
        for (&c, &n) in cur.iter().zip(&res) {
            if c != DYNAMIC {
                // 原来就静态：cast 的结果得一样
                if n != c {
                    return false;
                }
                shape.push(c);
                continue;
            }
            let Some(&v) = dynamic.next() else { return false };
            if n == DYNAMIC {
                sizes.push(v);
            }
            shape.push(n);
        }
        // 结果类型：cast 的元素类型与编码、新形状
        let Some(ty) = tensor_like(rw.ssa().interners().legacy_type(r.dest), &shape, true) else { return false };
        let n = rw.create(
            &tensor::EmptyOp {
                dynamic_sizes: sizes,
                result: rw.ssa().interners().legacy_ty(&ty),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// `concat` 的拼接维
fn concat_dim(r: &tensor::ConcatOp) -> Option<usize> {
    usize::try_from(Const::try_from(&r.dim).ok()?.as_int()?.signed()).ok()
}

/// 按输入类型推出的结果形状（MLIR 的 `ConcatOp::inferResultType`）：其他维取任一个静态大小，拼接维求和（有动态则动态）
fn concat_shape(inputs: &[Vec<i64>], dim: usize) -> Option<Vec<i64>> {
    let rank = inputs.first()?.len();
    let mut shape = Vec::with_capacity(rank);
    for i in 0..rank {
        let col = inputs.iter().map(|s| s.get(i).copied());
        if i == dim {
            let mut sum = 0i64;
            for d in col {
                let d = d?;
                sum = if d == DYNAMIC || sum == DYNAMIC { DYNAMIC } else { sum.checked_add(d)? };
            }
            shape.push(sum);
        } else {
            let mut size = DYNAMIC;
            for d in col {
                let d = d?;
                if size == DYNAMIC {
                    size = d;
                }
            }
            shape.push(size);
        }
    }
    Some(shape)
}

/// 输入的形状
fn input_shapes(rw: &Rewriter<'_, '_>, inputs: &[ValueId]) -> Option<Vec<Vec<i64>>> {
    inputs.iter().map(|&v| tensor_shape(rw.ssa().value(v).ty())).collect()
}

/// 只有一个输入的 `concat` 换成 `cast`（MLIR 的 `SingleInputConcatOp`）
struct SingleInputConcatOp;

impl<'a> Rule<'a> for SingleInputConcatOp {
    type Root = tensor::ConcatOp;

    fn rewrite(&self, r: &tensor::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let [x] = *r.inputs else { return false };
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: x, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 按推出的结果形状让各输入更静态：不够静态的输入前插 `cast`（MLIR 的 `InferConcatOperandTypes`）
struct InferConcatOperandTypes;

impl<'a> Rule<'a> for InferConcatOperandTypes {
    type Root = tensor::ConcatOp;

    fn rewrite(&self, r: &tensor::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(dim), Some(shapes)) = (concat_dim(r), input_shapes(rw, &r.inputs)) else { return false };
        let Some(mut shape) = concat_shape(&shapes, dim) else { return false };
        let elem = rw.ssa().value(r.inputs[0]).ty().element_type().clone().into_static();
        let mut changed = false;
        for (i, (&x, s)) in r.inputs.iter().zip(&shapes).enumerate() {
            shape[dim] = s[dim];
            let ty = Type::tensor(&shape, elem.clone());
            let operand_ty = rw.ssa().value(x).ty().clone().into_static();
            if preserves_static_information(&ty, &operand_ty) {
                continue;
            }
            let dest_ty = rw.ssa().interners().legacy_ty(&ty);
            let c = rw.create_value(&tensor::CastOp { source: x, dest: dest_ty, ..Default::default() }, op);
            rw.set_operand(op, i, c);
            changed = true;
        }
        changed
    }
}

/// 推出的结果形状比结果类型更静态：用它建新 `concat`，再 `cast` 回原类型（MLIR 的 `InferConcatResultType`）
struct InferConcatResultType;

impl<'a> Rule<'a> for InferConcatResultType {
    type Root = tensor::ConcatOp;

    fn rewrite(&self, r: &tensor::ConcatOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(dim), Some(shapes)) = (concat_dim(r), input_shapes(rw, &r.inputs)) else { return false };
        let Some(shape) = concat_shape(&shapes, dim) else { return false };
        let elem = rw.ssa().value(r.inputs[0]).ty().element_type().clone().into_static();
        let ty = Type::tensor(&shape, elem);
        if preserves_static_information(&ty, rw.ssa().interners().legacy_type(r.result)) {
            return false;
        }
        let n = rw.create(
            &tensor::ConcatOp {
                inputs: r.inputs.clone(),
                dim: r.dim.clone(),
                result: rw.ssa().interners().legacy_ty(&ty),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// 常量动态大小并进类型（负的不并；MLIR 的 `foldDynamicToStaticDimSizes`）：(新形状, 剩下的动态大小)；没有可并的为 `None`
fn fold_dynamic_sizes(rw: &Rewriter<'_, '_>, ty: &Type<'_>, dynamic: &[ValueId]) -> Option<(Vec<i64>, Vec<ValueId>)> {
    let mut shape = tensor_shape(ty)?;
    let mut sizes = dynamic.iter();
    let mut rest = Vec::new();
    let mut changed = false;
    for d in shape.iter_mut().filter(|d| **d == DYNAMIC) {
        let &v = sizes.next()?;
        match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
            Some(k) if k >= 0 => {
                *d = k;
                changed = true;
            }
            _ => rest.push(v),
        }
    }
    changed.then_some((shape, rest))
}

/// `tensor.generate` 的常量动态大小并进类型，再 `cast` 回原类型（MLIR 的 `StaticTensorGenerate`）
struct StaticTensorGenerate;

impl<'a> Rule<'a> for StaticTensorGenerate {
    type Root = tensor::GenerateOp;

    fn rewrite(&self, r: &tensor::GenerateOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((shape, rest)) = fold_dynamic_sizes(rw, rw.ssa().interners().legacy_type(r.result), &r.dynamic_extents) else {
            return false;
        };
        let Some(ty) = tensor_like(rw.ssa().interners().legacy_type(r.result), &shape, true) else { return false };
        let n = rw.create(
            &tensor::GenerateOp {
                dynamic_extents: rest,
                result: rw.ssa().interners().legacy_ty(&ty),
                ..Default::default()
            },
            op,
        );
        let nr = rw.ssa().op(n).region(0);
        rw.inline_region(r.body, nr);
        let v = rw.ssa().op(n).result(0);
        let dest_ty = rw.ssa().interners().legacy_ty(rw.ssa().interners().legacy_type(r.result));
        let v = rw.create_value(&tensor::CastOp { source: v, dest: dest_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// `extract(generate(..), idx)`，generate 删了也无妨：把生成体以 `idx` 为参数克隆到 extract 前（MLIR 的
/// `ExtractFromTensorGenerate`）
struct ExtractFromTensorGenerate;

impl<'a> Rule<'a> for ExtractFromTensorGenerate {
    type Root = tensor::ExtractOp;

    fn rewrite(&self, r: &tensor::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(g) = rw.ssa().value(r.tensor).defining_op().filter(|&d| rw.ssa().op(d).is::<tensor::GenerateOp>()) else {
            return false;
        };
        if !rw.dialects().would_be_trivially_dead(rw.ctx(), rw.ssa(), g) {
            return false;
        }
        let Some(gen_op) = rw.ssa().op(g).get::<tensor::GenerateOp>() else { return false };
        let Some(&b) = rw.ssa().region(gen_op.body).blocks().first() else { return false };
        let mut map = Mapping::default();
        for (&a, &i) in rw.ssa().block(b).args().to_vec().iter().zip(&r.indices) {
            map.map_value(a, i);
        }
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        let Some((&term, body)) = ops.split_last() else { return false };
        let Some(y) = rw.ssa().op(term).get::<tensor::YieldOp>() else { return false };
        for &o in body {
            rw.clone(o, &mut map, At::Before(op));
        }
        let v = map.value(y.value);
        rw.replace(op, &[v]);
        true
    }
}

/// 有操作数是常量 index（先让常量参数折叠规则处理）
fn has_constant_index(rw: &Rewriter<'_, '_>, op: OpId) -> bool {
    rw.ssa()
        .op(op)
        .operands()
        .iter()
        .any(|&v| *rw.ssa().value(v).ty() == Type::Index && rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()).is_some())
}

/// `v` 由可以并进使用者的 `tensor.cast` 得来时，cast 的源（MLIR 的 `canFoldIntoConsumerOp`）
fn consumer_cast_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let c = rw.ssa().value(v).defining::<tensor::CastOp>()?;
    preserves_static_information(rw.ssa().interners().legacy_type(c.dest), rw.ssa().value(c.source).ty()).then_some(c.source)
}

/// `extract_slice(cast(x))`，cast 只丢静态信息、切片在 `x` 里不越界：直接切 `x`（MLIR 的 `ExtractSliceOpCastFolder`）
struct ExtractSliceOpCastFolder;

impl<'a> Rule<'a> for ExtractSliceOpCastFolder {
    type Root = tensor::ExtractSliceOp;

    fn rewrite(&self, r: &tensor::ExtractSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if has_constant_index(rw, op) {
            return false;
        }
        let Some(src) = consumer_cast_source(rw, r.source) else { return false };
        let Some(shape) = tensor_shape(rw.ssa().value(src).ty()) else { return false };
        let s = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        if !s.in_bounds(&shape) {
            return false;
        }
        let n = rw.create(&tensor::ExtractSliceOp { source: src, ..r.clone() }, op);
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// 插入切片的源 / 目标是可并的 `cast` 时改用 cast 的源（MLIR 的 `InsertSliceOpCastFolder`）：
/// (新源, 新目标, 新的切片参数)
fn insert_cast_fold(rw: &Rewriter<'_, '_>, op: OpId, source: ValueId, dest: ValueId, s: &Slice) -> Option<(ValueId, ValueId, Slice)> {
    if has_constant_index(rw, op) {
        return None;
    }
    let (sc, dc) = (consumer_cast_source(rw, source), consumer_cast_source(rw, dest));
    if sc.is_none() && dc.is_none() {
        return None;
    }
    let (src, dst) = (sc.unwrap_or(source), dc.unwrap_or(dest));
    let (src_ty, dst_ty) = (rw.ssa().value(src).ty().clone().into_static(), rw.ssa().value(dst).ty().clone().into_static());
    let (src_shape, dst_shape) = (tensor_shape(&src_ty)?, tensor_shape(&dst_ty)?);
    let mut statics = s.static_sizes();
    let mask = rank_reduction_mask(&statics, &src_shape, true)?;
    let mut sizes = s.sizes.clone();
    let mut k = 0;
    for (i, size) in statics.iter_mut().enumerate() {
        if mask[i] {
            continue;
        }
        // 与 MLIR 一样：只在源这一维静态时前进
        let Some(&d) = src_shape.get(k) else { break };
        if d != DYNAMIC {
            sizes[i] = Bound::Index(d);
            *size = d;
            k += 1;
        }
    }
    // 源类型得是按大小推出的类型降秩而来（MLIR 的 `verifyInsertSliceOp`）
    let expected = tensor_like(&dst_ty, &statics, true)?;
    if src_ty.element_type() != expected.element_type() || (src_shape != statics && rank_reduction_mask(&statics, &src_shape, false).is_none()) {
        return None;
    }
    let ns = Slice {
        offsets: s.offsets.clone(),
        sizes,
        strides: s.strides.clone(),
    };
    ns.in_bounds(&dst_shape).then_some((src, dst, ns))
}

struct InsertSliceOpCastFolder;

impl<'a> Rule<'a> for InsertSliceOpCastFolder {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, r: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let s = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        let Some((source, dest, s)) = insert_cast_fold(rw, op, r.source, r.dest, &s) else { return false };
        let dest_ty = rw.ssa().value(dest).ty().clone().into_static();
        let (offsets, static_offsets) = split(&s.offsets);
        let (sizes, static_sizes) = split(&s.sizes);
        let (strides, static_strides) = split(&s.strides);
        let n = rw.create(
            &tensor::InsertSliceOp {
                source,
                dest,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                result: rw.ssa().interners().legacy_ty(&dest_ty),
                ..Default::default()
            },
            op,
        );
        let mut v = rw.ssa().op(n).result(0);
        if dest_ty != *rw.ssa().interners().legacy_type(r.result) {
            v = rw.create_value(&tensor::CastOp { source: v, dest: r.result, ..Default::default() }, op);
        }
        rw.replace(op, &[v]);
        true
    }
}

struct ParallelInsertSliceOpCastFolder;

impl<'a> Rule<'a> for ParallelInsertSliceOpCastFolder {
    type Root = tensor::ParallelInsertSliceOp;

    fn rewrite(&self, r: &tensor::ParallelInsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let s = Slice {
            offsets: mixed(&r.static_offsets, &r.offsets),
            sizes: mixed(&r.static_sizes, &r.sizes),
            strides: mixed(&r.static_strides, &r.strides),
        };
        let Some((source, dest, s)) = insert_cast_fold(rw, op, r.source, r.dest, &s) else { return false };
        let (offsets, static_offsets) = split(&s.offsets);
        let (sizes, static_sizes) = split(&s.sizes);
        let (strides, static_strides) = split(&s.strides);
        rw.create(
            &tensor::ParallelInsertSliceOp {
                source,
                dest,
                offsets,
                sizes,
                strides,
                static_offsets,
                static_sizes,
                static_strides,
                ..Default::default()
            },
            op,
        );
        rw.replace(op, &[]);
        true
    }
}

/// 插入切片的常量大小比源类型更静态时，先把源 `cast` 成那个类型（MLIR 的 `InsertSliceOpSourceCastInserter`）
fn source_cast_type(rw: &Rewriter<'_, '_>, source: ValueId, dest: ValueId, sizes: &[Bound]) -> Option<Type<'static>> {
    let src_ty = rw.ssa().value(source).ty().clone().into_static();
    let mut shape = tensor_shape(&src_ty)?;
    if shape.len() != tensor_shape(rw.ssa().value(dest).ty())?.len() {
        return None;
    }
    for (d, &b) in shape.iter_mut().zip(sizes) {
        if let Some(k) = bound_int(rw, b) {
            if k < 0 {
                return None;
            }
            *d = k;
        }
    }
    let ty = tensor_like(&src_ty, &shape, true)?;
    // 形状兼容（静态维相等）且更静态
    (ty != src_ty && preserves_static_information(&src_ty, &ty)).then_some(ty)
}

struct InsertSliceOpSourceCastInserter;

impl<'a> Rule<'a> for InsertSliceOpSourceCastInserter {
    type Root = tensor::InsertSliceOp;

    fn rewrite(&self, r: &tensor::InsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = source_cast_type(rw, r.source, r.dest, &mixed(&r.static_sizes, &r.sizes)) else {
            return false;
        };
        let dest_ty = rw.ssa().interners().legacy_ty(&ty);
        let c = rw.create_value(&tensor::CastOp { source: r.source, dest: dest_ty, ..Default::default() }, op);
        let n = rw.create(&tensor::InsertSliceOp { source: c, ..r.clone() }, op);
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

struct ParallelInsertSliceOpSourceCastInserter;

impl<'a> Rule<'a> for ParallelInsertSliceOpSourceCastInserter {
    type Root = tensor::ParallelInsertSliceOp;

    fn rewrite(&self, r: &tensor::ParallelInsertSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = source_cast_type(rw, r.source, r.dest, &mixed(&r.static_sizes, &r.sizes)) else {
            return false;
        };
        // cast 放在 `scf.forall.in_parallel` 之前
        let at = rw.ssa().op(op).parent_op().filter(|&p| rw.ssa().op(p).is::<mlirformat::dialects::scf::InParallelOp>()).unwrap_or(op);
        let dest_ty = rw.ssa().interners().legacy_ty(&ty);
        let c = rw.create_value(&tensor::CastOp { source: r.source, dest: dest_ty, ..Default::default() }, at);
        rw.create(&tensor::ParallelInsertSliceOp { source: c, ..r.clone() }, op);
        rw.replace(op, &[]);
        true
    }
}
