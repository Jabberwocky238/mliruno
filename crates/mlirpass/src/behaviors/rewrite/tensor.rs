//! tensor 方言的规范化规则（MLIR `TensorOps.cpp`）：`tensor.cast` 连用合并；切片 op 把常量偏移 / 大小 / 步长
//! 并进静态数组（`OpWithOffsetSizesAndStridesConstantArgumentFolder`、`InsertSliceOpConstantArgumentFolder`）

use alloc::vec::Vec;

use mlircontext::{IntoStatic, OpId, Type, ValueId};
use mlirformat::dialects::tensor;

use super::super::region_branch::Bound;
use super::bounds::{DYNAMIC, bound_int, fold_constants, mixed, split, tensor_like, tensor_shape};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ChainedTensorCast);
    t.add(ReplaceEmptyTensorStaticShapeDims);
    t.add(ExtractSliceConstantArgumentFolder);
    t.add(InsertSliceConstantArgumentFolder);
    t.add(ParallelInsertSliceConstantArgumentFolder);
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

/// 新建 `tensor.cast %v : .. to ty`
fn cast(rw: &mut Rewriter<'_, '_>, v: ValueId, ty: Type<'static>, before: OpId) -> ValueId {
    let source_ty = rw.ssa().value_type(v).clone().into_static();
    let c = rw.create(
        &tensor::CastOp {
            source: v,
            source_ty,
            dest: ty,
            ..Default::default()
        },
        before,
    );
    rw.ssa().result(c, 0)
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
        let source_ty = rw.ssa().value_type(r.source).clone().into_static();
        let Some(src_shape) = tensor_shape(&source_ty) else { return false };
        if !s.in_bounds(&src_shape) {
            return false;
        }
        // 结果类型：不降秩的推断类型，再按原来的降秩方式去掉维（MLIR 的 `SliceReturnTypeCanonicalizer`）
        let Some(old_shape) = tensor_shape(&r.result) else { return false };
        let mut dropped = Vec::with_capacity(old.sizes.len());
        let mut pos = 0;
        for &b in &old.sizes {
            let one = bound_int(rw, b) == Some(1);
            if !one || old_shape.get(pos) == Some(&1) {
                pos += 1;
                dropped.push(false);
            } else {
                dropped.push(true);
            }
        }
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
                source_ty,
                result: ty.clone(),
                offsets_ty: Type::Index,
                sizes_ty: Type::Index,
                strides_ty: Type::Index,
                ..Default::default()
            },
            op,
        );
        let mut v = rw.ssa().result(n, 0);
        if ty != r.result {
            v = cast(rw, v, r.result.clone(), op);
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
    let src_ty = rw.ssa().value_type(source).clone().into_static();
    let rank = tensor_shape(&src_ty)?.len();
    let ty = canonical_source_type(rank, dest_ty, &s.static_sizes())?;
    Some(if ty != src_ty { cast(rw, source, ty, cast_before) } else { source })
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
        let Some(source) = fold_insert(rw, &mut s, r.source, &r.result, op) else { return false };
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
                source_ty: rw.ssa().value_type(source).clone().into_static(),
                result: r.result.clone(),
                offsets_ty: Type::Index,
                sizes_ty: Type::Index,
                strides_ty: Type::Index,
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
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
        let at = rw.ssa().parent_op(op).filter(|&p| rw.ssa().is::<mlirformat::dialects::scf::InParallelOp>(p)).unwrap_or(op);
        let dest_ty = rw.ssa().value_type(r.dest).clone().into_static();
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
                source_ty: rw.ssa().value_type(source).clone().into_static(),
                dest_ty,
                offsets_ty: Type::Index,
                sizes_ty: Type::Index,
                strides_ty: Type::Index,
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
        let Some(mut shape) = tensor_shape(&r.result) else { return false };
        let mut dynamic = Vec::new();
        let mut sizes = r.dynamic_sizes.iter();
        let mut changed = false;
        for d in shape.iter_mut().filter(|d| **d == DYNAMIC) {
            let Some(&v) = sizes.next() else { return false };
            match super::bounds::const_int(rw, v) {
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
        let Some(ty) = tensor_like(&r.result, &shape, true) else { return false };
        let n = rw.create(
            &tensor::EmptyOp {
                dynamic_sizes: dynamic,
                result: ty.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        let v = cast(rw, v, r.result.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}

/// `cast(cast(x))` 在不丢运行时检查时合成一个 cast（MLIR 的 `ChainedTensorCast`）
struct ChainedTensorCast;

impl<'a> Rule<'a> for ChainedTensorCast {
    type Root = tensor::CastOp;

    fn rewrite(&self, r: &tensor::CastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<tensor::CastOp>(r.source) else { return false };
        let src_ty = rw.ssa().value_type(inner.source).clone().into_static();
        let (Some(src), Some(mid), Some(res)) = (tensor_shape(&src_ty), tensor_shape(&inner.dest), tensor_shape(&r.dest)) else {
            return false;
        };
        let Some(first) = join_shapes(&src, &mid).and_then(|j| join_shapes(&j, &res)) else { return false };
        if join_shapes(&src, &res) != Some(first) {
            return false;
        }
        let v = cast(rw, inner.source, r.dest.clone(), op);
        rw.replace(op, &[v]);
        true
    }
}
