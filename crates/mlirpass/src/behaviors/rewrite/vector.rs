//! vector 方言的规范化规则（MLIR `VectorOps.cpp` 的各 `getCanonicalizationPatterns`）。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{ApInt, Const, Shaped, Scalar};
use mlirformat::dialects::{arith, ub, vector};

use super::{Rewriter, Rule, RuleTable};
use crate::behaviors::fold::mask_format;

/// `vector.mask` 的折叠（上游 `MaskOp::fold`：空的、遮罩全真的），给只想要贪婪驱动顺带折叠的地方用
pub(crate) fn register_mask_folds(t: &mut RuleTable) {
    t.add(EmptyMaskOp).add(AllTrueMaskOp);
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(CreateMaskFolder)
        .add(StridedSliceFolder)
        .add(StridedSliceCreateMaskFolder)
        .add(StridedSliceConstantMaskFolder)
        .add(StridedSliceBroadcast)
        .add(StridedSliceSplat)
        .add(ContiguousExtractStridedSliceToExtract)
        .add(FoldInsertStridedSliceSplat)
        .add(FoldInsertStridedSliceOfExtract)
        .add(InsertStridedSliceConstantFolder)
        .add(ShuffleSplat)
        .add(ShuffleInterleave)
        .add(Canonicalize0DShuffleOp)
        .add(FoldUnusedShuffleOperand)
        .add(BroadcastFolder)
        .add(BroadcastToShapeCast)
        .add(ExtractOpFromBroadcast)
        .add(ExtractOpFromCreateMask)
        .add(ExtractOpFromConstantMask)
        .add(ExtractToShapeCast)
        .add(FoldExtractFromInsertUnitDim)
        .add(ExtractFromShapeCastToShapeCast)
        .add(ExtractFromFromElements)
        .add(FoldTransposeCreateMask)
        .add(FoldTransposeShapeCast)
        .add(TransposeFolder)
        .add(FoldTransposeSplat)
        .add(FoldTransposeFromElements)
        .add(FoldTransposeBroadcast)
        .add(ShapeCastCreateMaskFolderTrailingOneDim)
        .add(ShapeCastBroadcastFolder)
        .add(FoldShapeCastOfFromElements)
        .add(InsertToBroadcast)
        .add(InsertSplatToSplat)
        .add(InsertChainFullyInitialized)
        .add(FromElementsAsBroadcast)
        .add(FromElementsToShapeCast)
        .add(ToElementsOfBroadcast)
        .add(ElideSingleElementReduction)
        .add(ElideUnitDimsInMultiDimReduction)
        .add(EmptyMaskOp)
        .add(AllTrueMaskOp)
        .add(GatherFolder)
        .add(FoldContiguousGather)
        .add(ScatterFolder)
        .add(FoldContiguousScatter)
        .add(InterleaveDeinterleaveFolder)
        .add(MaskedLoadFolder)
        .add(MaskedStoreFolder)
        .add(ExpandLoadFolder)
        .add(CompressStoreFolder)
        .add(StepCompareFolder)
        .add(FoldWaw);
}

/// MLIR `populateVectorToVectorCanonicalizationPatterns` 的那几条（各转换 pass 的贪心预处理用）
pub(super) fn register_to_vector(t: &mut RuleTable) {
    t.add(CreateMaskFolder)
        .add(MaskedLoadFolder)
        .add(MaskedStoreFolder)
        .add(GatherFolder)
        .add(ScatterFolder)
        .add(ExpandLoadFolder)
        .add(CompressStoreFolder)
        .add(StridedSliceConstantMaskFolder)
        .add(TransposeFolder);
}


/// `create_mask` 的各维大小都是常量 → `constant_mask`（截到 `[0, 维长]`，有一维为 0 则全为 0）。
/// 可伸缩维只接受 ≤ 0 的常量（全假）。MLIR `CreateMaskFolder`（vscale 倍数的情形未做）
struct CreateMaskFolder;

impl<'a> Rule<'a> for CreateMaskFolder {
    type Root = vector::CreateMaskOp;

    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let shape: Vec<Dim> = match Shaped::of(r.result, ctx).and_then(|s| s.shape) {
            Some([]) | None => alloc::vec![Dim::Static(1)],
            Some(s) => s.to_vec(),
        };
        let mut dims = Vec::with_capacity(r.mask_dim_sizes.len());
        for (i, &v) in r.mask_dim_sizes.iter().enumerate() {
            let Some(n) = rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) else { return false };
            let (size, scalable) = match shape.get(i) {
                Some(Dim::Static(k)) => (k, false),
                Some(Dim::Scalable(k)) => (k, true),
                _ => return false,
            };
            if scalable && n >= 0 {
                return false;
            }
            dims.push(n.clamp(0, *size));
        }
        if dims.contains(&0) {
            dims.iter_mut().for_each(|d| *d = 0);
        }
        let m = rw.create(
            &vector::ConstantMaskOp {
                mask_dim_sizes: ctx.dense_i64(&dims),
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(m).results()[0];
        rw.replace(op, &[v]);
        true
    }
}

/// `extract_strided_slice` 的（偏移，大小），步长不全为 1 时 `None`（MLIR `hasNonUnitStrides`）
fn unit_slice(ctx: &Context, r: &vector::ExtractStridedSliceOp) -> Option<(Vec<i64>, Vec<i64>)> {
    Const::ints_of(ctx, r.strides)?.iter().all(|&s| s == 1).then_some(())?;
    Some((Const::ints_of(ctx, r.offsets)?, Const::ints_of(ctx, r.sizes)?))
}


/// 从 `source` 按（偏移，大小，步长）取切片的 op；结果类型：前面的维取 `sizes`，其余同源（MLIR `ExtractStridedSliceOp::build`）
fn strided_slice(rw: &Rewriter<'_, '_>, source: ValueId, offsets: &[i64], sizes: &[i64], strides: &[i64]) -> Option<vector::ExtractStridedSliceOp> {
    let ctx = rw.ctx();
    let src = rw.ssa().value(source).ty();
    let shape = Shaped::of(src, ctx).and_then(|s| s.shape)?;
    let dims: Vec<i64> = shape.iter().enumerate().map(|(i, d)| sizes.get(i).copied().unwrap_or(match d {
        Dim::Static(n) | Dim::Scalable(n) => *n,
        Dim::Dynamic => Shaped::DYNAMIC,
    })).collect();
    let scalable: Vec<bool> = shape.iter().map(|d| matches!(d, Dim::Scalable(_))).collect();
    Some(vector::ExtractStridedSliceOp {
        source,
        offsets: ctx.int_array(offsets),
        sizes: ctx.int_array(sizes),
        strides: ctx.int_array(strides),
        result: ctx.scalable_vector(&dims, &scalable, ctx.elem(src).clone()),
        ..Default::default()
    })
}

/// `extract_strided_slice(extract_strided_slice(x))` → 一个 `extract_strided_slice(x)`（偏移相加）。MLIR `StridedSliceFolder`
struct StridedSliceFolder;

impl<'a> Rule<'a> for StridedSliceFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(first) = rw.ssa().value(r.source).defining::<vector::ExtractStridedSliceOp>() else { return false };
        let (Some((o2, s2)), Some((o1, s1))) = (unit_slice(ctx, r), unit_slice(ctx, &first)) else { return false };
        let Some(src_shape) = Shaped::dims_of(rw.ssa().value(first.source).ty(), ctx) else { return false };
        let rank = o1.len().max(o2.len());
        let offsets: Vec<i64> = (0..rank).map(|i| o1.get(i).unwrap_or(&0) + o2.get(i).unwrap_or(&0)).collect();
        let sizes: Vec<i64> = (0..rank).map(|i| *s2.get(i).or(s1.get(i)).unwrap_or(&src_shape[i])).collect();
        let n = vector::ExtractStridedSliceOp {
            source: first.source,
            offsets: ctx.int_array(&offsets),
            sizes: ctx.int_array(&sizes),
            strides: ctx.int_array(&alloc::vec![1; rank]),
            result: r.result.clone(),
            ..Default::default()
        };
        rw.replace_with(op, &n);
        true
    }
}

/// `extract_strided_slice(create_mask(ub..))` → `create_mask(ub - 偏移 ..)`（create_mask 自带截断，不必夹）。MLIR `StridedSliceCreateMaskFolder`
struct StridedSliceCreateMaskFolder;

impl<'a> Rule<'a> for StridedSliceCreateMaskFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(mask) = rw.ssa().value(r.source).defining::<vector::CreateMaskOp>() else { return false };
        let Some((offsets, _)) = unit_slice(ctx, r) else { return false };
        let mut dims = mask.mask_dim_sizes.clone();
        for (d, &off) in dims.iter_mut().zip(&offsets) {
            let ty_id = rw.ssa().value(*d).ty();
            let ty = rw.ssa().value(*d).ty().clone();
            let c = rw.create(&arith::Constant { value: ctx.attr(AttrData::int(off.into(), Some(ty.clone()))), result: ty_id, ..Default::default() }, op);
            let c = rw.ssa().op(c).results()[0];
            let s = rw.create(&arith::SubI { lhs: *d, rhs: c, result: ty_id, ..Default::default() }, op);
            *d = rw.ssa().op(s).results()[0];
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::CreateMaskOp { mask_dim_sizes: dims, result: result_ty, ..Default::default() });
        true
    }
}

/// `extract_strided_slice(constant_mask)` → `constant_mask`（切出的界；有一维为 0 则全为 0）。MLIR `StridedSliceConstantMaskFolder`
struct StridedSliceConstantMaskFolder;

impl<'a> Rule<'a> for StridedSliceConstantMaskFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(mask) = rw.ssa().value(r.source).defining::<vector::ConstantMaskOp>() else { return false };
        let (Some((offsets, sizes)), Some(bounds)) = (unit_slice(ctx, r), Const::ints_of(ctx, mask.mask_dim_sizes)) else { return false };
        let mut dims: Vec<i64> = bounds.iter().zip(offsets.iter().zip(&sizes)).map(|(&b, (&o, &s))| ((o + s).min(b) - o).max(0)).collect();
        dims.extend_from_slice(&bounds[dims.len()..]);
        if dims.contains(&0) {
            dims.iter_mut().for_each(|d| *d = 0);
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::ConstantMaskOp { mask_dim_sizes: ctx.dense_i64(&dims), result: result_ty, ..Default::default() });
        true
    }
}

/// `extract_strided_slice(broadcast(x))` → `broadcast(x)` 或 `broadcast(extract_strided_slice(x))`（源的维被切小才要切）。MLIR `StridedSliceBroadcast`
struct StridedSliceBroadcast;

impl<'a> Rule<'a> for StridedSliceBroadcast {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.source).defining::<vector::BroadcastOp>() else { return false };
        let src_dims = Shaped::dims_of(rw.ssa().value(b.source).ty(), ctx).unwrap_or_default();
        let Some(dst_dims) = Shaped::dims_of(r.result, ctx) else { return false };
        let diff = dst_dims.len() - src_dims.len();
        let needs_slice = src_dims.iter().enumerate().any(|(i, &d)| d != 1 && d != dst_dims[i + diff]);
        let mut source = b.source;
        if needs_slice {
            let (Some(offsets), Some(sizes), Some(strides)) = (Const::ints_of(ctx, r.offsets), Const::ints_of(ctx, r.sizes), Const::ints_of(ctx, r.strides)) else { return false };
            let drop = |v: &[i64]| v[diff.min(v.len())..].to_vec();
            let (mut offsets, mut sizes, strides) = (drop(&offsets), drop(&sizes), drop(&strides));
            for (i, &d) in src_dims.iter().enumerate() {
                if d == 1 && i < offsets.len() {
                    offsets[i] = 0;
                    sizes[i] = 1;
                }
            }
            let Some(s) = strided_slice(rw, source, &offsets, &sizes, &strides) else { return false };
            let s = rw.create(&s, op);
            source = rw.ssa().op(s).results()[0];
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// `extract_strided_slice(broadcast(标量 v))` → `broadcast(v)`。MLIR `StridedSliceSplat`
struct StridedSliceSplat;

impl<'a> Rule<'a> for StridedSliceSplat {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.source).defining::<vector::BroadcastOp>() else { return false };
        if Shaped::of(rw.ssa().value(b.source).ty(), ctx).is_some() {
            return false;
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: b.source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// 连续的 N 维切片（外层各维大小 1、内层整维）→ `shape_cast(extract)`。MLIR `ContiguousExtractStridedSliceToExtract`
struct ContiguousExtractStridedSliceToExtract;

impl<'a> Rule<'a> for ContiguousExtractStridedSliceToExtract {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some((offsets, sizes)) = unit_slice(ctx, r) else { return false };
        let src_ty = rw.ssa().value(r.source).ty();
        let Some(shape) = Shaped::dims_of(src_ty, ctx) else { return false };
        if Shaped::vector(src_ty, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) || shape.is_empty() {
            return false;
        }
        let mut n = sizes.len();
        while n > 0 && sizes[n - 1] == shape[n - 1] {
            n -= 1;
        }
        if n == 0 || (n == shape.len() && sizes.len() == shape.len()) || sizes[..n].iter().any(|&s| s != 1) {
            return false;
        }
        while n + 1 < sizes.len() && sizes[n] == 1 {
            n += 1;
        }
        let e = vector::ExtractOp {
            source: r.source,
            static_position: ctx.dense_i64(&offsets[..n]),
            result: ctx.scalable_vector(&shape[n..], &alloc::vec![false; shape.len() - n], ctx.elem(src_ty).clone()),
            ..Default::default()
        };
        let e = rw.create(&e, op);
        let e = rw.ssa().op(e).results()[0];
        let result_ty = r.result;
        rw.replace_with(op, &vector::ShapeCastOp { source: e, result: result_ty, ..Default::default() });
        true
    }
}


/// `v` 由标量的 `broadcast` 定义时那个标量（MLIR `getScalarSplatSource`）
fn scalar_splat_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let b = rw.ssa().value(v).defining::<vector::BroadcastOp>()?;
    Shaped::of(rw.ssa().value(b.source).ty(), ctx).is_none().then_some(b.source)
}

/// `insert_strided_slice(splat(v), splat(v))` → 目标。MLIR `FoldInsertStridedSliceSplat`
struct FoldInsertStridedSliceSplat;

impl<'a> Rule<'a> for FoldInsertStridedSliceSplat {
    type Root = vector::InsertStridedSliceOp;

    fn rewrite(&self, r: &vector::InsertStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = scalar_splat_source(rw, r.value_to_store) else { return false };
        if scalar_splat_source(rw, r.dest) != Some(s) {
            return false;
        }
        rw.replace(op, &[r.dest]);
        true
    }
}

/// `insert_strided_slice(extract_strided_slice(dst), dst)`（偏移、步长相同）→ `dst`。MLIR `FoldInsertStridedSliceOfExtract`
struct FoldInsertStridedSliceOfExtract;

impl<'a> Rule<'a> for FoldInsertStridedSliceOfExtract {
    type Root = vector::InsertStridedSliceOp;

    fn rewrite(&self, r: &vector::InsertStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(e) = rw.ssa().value(r.value_to_store).defining::<vector::ExtractStridedSliceOp>() else { return false };
        if e.source != r.dest || Const::ints_of(ctx, e.strides) != Const::ints_of(ctx, r.strides) || Const::ints_of(ctx, e.offsets) != Const::ints_of(ctx, r.offsets) {
            return false;
        }
        rw.replace(op, &[r.dest]);
        true
    }
}

/// `insert_strided_slice(常量, 常量)` → 常量（目标超过 256 个元素且不只一处用时不做；步长须为 1）。MLIR `InsertStridedSliceConstantFolder`
struct InsertStridedSliceConstantFolder;

impl<'a> Rule<'a> for InsertStridedSliceConstantFolder {
    type Root = vector::InsertStridedSliceOp;

    fn rewrite(&self, r: &vector::InsertStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let dest_ty_id = rw.ssa().value(r.dest).ty();
        let dest_ty = rw.ssa().value(r.dest).ty().clone();
        let Some(dst_shape) = Shaped::dims_of(dest_ty, ctx) else { return false };
        if Shaped::vector(dest_ty, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) {
            return false;
        }
        let total: i64 = dst_shape.iter().product();
        if total > 256 && rw.ssa().value(r.dest).uses().len() != 1 {
            return false;
        }
        let (Some(da), Some(sa)) = (rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), r.dest), rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), r.value_to_store)) else { return false };
        if ctx.is_poison(da) || ctx.is_poison(sa) {
            return false;
        }
        let (Some(dk), Some(sk)) = (Const::of(ctx, da), Const::of(ctx, sa)) else { return false };
        let (Some(offsets), Some(strides)) = (Const::ints_of(ctx, r.offsets), Const::ints_of(ctx, r.strides)) else { return false };
        if !dk.elements || !sk.elements || strides.iter().any(|&s| s != 1) {
            return false;
        }
        let Some(slice) = Shaped::dims_of(rw.ssa().value(r.value_to_store).ty(), ctx) else { return false };
        let n_slice: i64 = slice.iter().product();
        if n_slice <= 0 || offsets.len() != dst_shape.len() {
            return false;
        }
        let mut values: Vec<_> = (0..total as usize).map(|i| dk.at(i)).collect();
        let diff = dst_shape.len() - slice.len();
        let mut pos = offsets.clone();
        for j in 0..n_slice as usize {
            let lin = pos.iter().zip(&dst_shape).fold(0i64, |acc, (&p, &d)| acc * d + p);
            values[lin as usize] = sk.at(j);
            let mut d = pos.len();
            while d > diff {
                d -= 1;
                pos[d] += 1;
                if pos[d] < offsets[d] + slice[d - diff] {
                    break;
                }
                pos[d] = offsets[d];
            }
        }
        if values.iter().all(|v| *v == values[0]) {
            values.truncate(1);
        }
        let k = Const { ty: dest_ty.clone(), values, elements: true };
        rw.replace_with(op, &arith::Constant { value: k.into_attr(ctx), result: dest_ty_id, ..Default::default() });
        true
    }
}

/// `shuffle(splat(v), splat(v))` → `broadcast(v)`。MLIR `ShuffleSplat`
struct ShuffleSplat;

impl<'a> Rule<'a> for ShuffleSplat {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = scalar_splat_source(rw, r.v1) else { return false };
        if scalar_splat_source(rw, r.v2) != Some(s) {
            return false;
        }
        let vector_ty = r.vector;
        rw.replace_with(op, &vector::BroadcastOp { source: s, vector: vector_ty, ..Default::default() });
        true
    }
}

/// 交错取两个同类型 1 维向量的 `shuffle`（mask 为 `0, n, 1, n+1, ..`）→ `interleave`。MLIR `ShuffleInterleave`
struct ShuffleInterleave;

impl<'a> Rule<'a> for ShuffleInterleave {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(res) = Shaped::dims_of(r.vector, ctx) else { return false };
        if Shaped::vector(r.vector, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) || res.len() != 1 {
            return false;
        }
        let (t1, t2) = (rw.ssa().value(r.v1).ty(), rw.ssa().value(r.v2).ty());
        let Some(n1) = ctx.element_count(t1) else { return false };
        if t1 != t2 || (n1 * 2) as i64 != res[0] {
            return false;
        }
        let Some(mask) = Const::ints_of(ctx, r.mask) else { return false };
        let half = res[0] / 2;
        if (0..half).any(|i| mask[2 * i as usize] != i || mask[2 * i as usize + 1] != half + i) {
            return false;
        }
        let result_ty = r.vector;
        rw.replace_with(op, &vector::InterleaveOp { lhs: r.v1, rhs: r.v2, result: result_ty, ..Default::default() });
        true
    }
}

/// 0 维输入、mask 只有一项的 `shuffle` → `broadcast`（mask 为 0 取 `v1`，否则 `v2`）。MLIR `Canonicalize0DShuffleOp`
struct Canonicalize0DShuffleOp;

impl<'a> Rule<'a> for Canonicalize0DShuffleOp {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if Shaped::dims_of(rw.ssa().value(r.v1).ty(), ctx).is_none_or(|d| !d.is_empty()) {
            return false;
        }
        let Some(mask) = Const::ints_of(ctx, r.mask) else { return false };
        if mask.len() != 1 {
            return false;
        }
        let source = if mask[0] == 0 { r.v1 } else { r.v2 };
        let vector_ty = r.vector;
        rw.replace_with(op, &vector::BroadcastOp { source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// mask 全是 poison → `ub.poison`；没被 mask 用到的操作数换成 `ub.poison`。MLIR `FoldUnusedShuffleOperand`
struct FoldUnusedShuffleOperand;

impl<'a> Rule<'a> for FoldUnusedShuffleOperand {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(mask) = Const::ints_of(ctx, r.mask) else { return false };
        if mask.iter().all(|&m| m == -1) {
            let h_result = r.vector;
            rw.replace_with(op, &ub::PoisonOp { result: h_result, ..Default::default() });
            return true;
        }
        let n1 = Shaped::dims_of(rw.ssa().value(r.v1).ty(), ctx).map_or(1, |d| d.first().copied().unwrap_or(1));
        let unused1 = !mask.iter().any(|&m| m != -1 && m < n1);
        let unused2 = !mask.iter().any(|&m| m != -1 && m >= n1);
        for (unused, v, i) in [(unused1, r.v1, 0), (unused2, r.v2, 1)] {
            if !unused || rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), v).is_some_and(|a| ctx.is_poison(a)) {
                continue;
            }
            let ty = rw.ssa().value(v).ty();
            let p = rw.create(&ub::PoisonOp { result: ty, ..Default::default() }, op);
            let p = rw.ssa().op(p).results()[0];
            rw.set_operand(op, i, p);
            return true;
        }
        false
    }
}

/// `broadcast(broadcast(x))` → `broadcast(x)`。MLIR `BroadcastFolder`
struct BroadcastFolder;

impl<'a> Rule<'a> for BroadcastFolder {
    type Root = vector::BroadcastOp;

    fn rewrite(&self, r: &vector::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.ssa().value(r.source).defining::<vector::BroadcastOp>() else { return false };
        let vector_ty = r.vector;
        rw.replace_with(op, &vector::BroadcastOp { source: inner.source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// 元素个数不变的向量 `broadcast` → `shape_cast`。MLIR `BroadcastToShapeCast`
struct BroadcastToShapeCast;

impl<'a> Rule<'a> for BroadcastToShapeCast {
    type Root = vector::BroadcastOp;

    fn rewrite(&self, r: &vector::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src = rw.ssa().value(r.source).ty();
        if Shaped::of(src, ctx).is_none() || ctx.element_count(src).is_none() || ctx.element_count(src) != ctx.element_count(r.vector) {
            return false;
        }
        let result_ty = r.vector;
        rw.replace_with(op, &vector::ShapeCastOp { source: r.source, result: result_ty, ..Default::default() });
        true
    }
}

/// `v` 由类似 broadcast 的 op 定义时它的输入：`broadcast`，或只在前面补 1 的 `shape_cast`（MLIR `isBroadcastLike`）
fn broadcast_like_input(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let ctx = rw.ctx();
    if let Some(b) = rw.ssa().value(v).defining::<vector::BroadcastOp>() {
        return Some(b.source);
    }
    let sc = rw.ssa().value(v).defining::<vector::ShapeCastOp>()?;
    let (src, dst) = (Shaped::dims_of(rw.ssa().value(sc.source).ty(), ctx)?, Shaped::dims_of(sc.result, ctx)?);
    (src.len() <= dst.len() && dst[dst.len() - src.len()..] == src[..]).then_some(sc.source)
}

/// `src` 能 `broadcast` 成向量类型 `dst`（MLIR `isBroadcastableTo`）
fn broadcastable(ctx: &Context, src: Ty, dst: Ty) -> bool {
    let Some(d) = Shaped::of(dst, ctx).and_then(|s| s.shape) else { return false };
    let Some(s) = Shaped::of(src, ctx).and_then(|s| s.shape) else { return src == ctx.elem(dst) };
    if s.len() > d.len() {
        return false;
    }
    let lead = d.len() - s.len();
    s.iter().zip(&d[lead..]).all(|(s, d)| match (s, d) {
        (Dim::Static(1), Dim::Static(_) | Dim::Scalable(_)) => true,
        (Dim::Scalable(1), Dim::Scalable(1)) => true,
        (Dim::Static(a), Dim::Static(b)) | (Dim::Scalable(a), Dim::Scalable(b)) => a == b && !matches!(s, Dim::Scalable(1)),
        _ => false,
    })
}

/// 类型为 `ty`、全是 `b` 的 i1 常量（向量为 splat）
fn bool_constant<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, ty: Ty, b: bool) {
    let ctx = rw.ctx();
    let k = Const { ty: ty.clone(), values: alloc::vec![Scalar::Int(ApInt::new(1, i128::from(b)))], elements: Shaped::of(ty, ctx).is_some() };
    let h_result = ty;
    rw.replace_with(op, &arith::Constant { value: k.into_attr(ctx), result: h_result, ..Default::default() });
}

/// `extract(broadcast(x))`（结果是向量、`x` 能直接 broadcast 到结果）→ `broadcast(x)`。MLIR `ExtractOpFromBroadcast`
struct ExtractOpFromBroadcast;

impl<'a> Rule<'a> for ExtractOpFromBroadcast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(src) = broadcast_like_input(rw, r.source) else { return false };
        if Shaped::of(r.result, ctx).is_none() || !broadcastable(ctx, rw.ssa().value(src).ty(), r.result) {
            return false;
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: src, vector: vector_ty, ..Default::default() });
        true
    }
}


/// `extract(create_mask)` → 全假常量（某个取的位置在界外，或 mask 本身全假）或剩下维的 `create_mask`。MLIR `ExtractOpFromCreateMask`
struct ExtractOpFromCreateMask;

impl<'a> Rule<'a> for ExtractOpFromCreateMask {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(mask) = rw.ssa().value(r.source).defining::<vector::CreateMaskOp>() else { return false };
        let (Some(pos), Some(shape)) = (Const::ints_of(ctx, r.static_position), Shaped::dims_of(mask.result, ctx)) else { return false };
        if Shaped::of(r.result, ctx).is_none() {
            return false;
        }
        let mut all_false = mask.mask_dim_sizes.iter().any(|&v| rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)).is_some_and(|n| n <= 0));
        let mut unknown = false;
        for (i, &p) in pos.iter().enumerate() {
            if all_false {
                break;
            }
            let Some(bound) = rw.ssa().value(mask.mask_dim_sizes[i]).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)) else {
                unknown = true;
                continue;
            };
            if p != i64::MIN {
                all_false |= p >= bound;
            } else if bound < shape[i] {
                unknown = true;
            }
        }
        if all_false {
            let h3 = r.result.clone();
            bool_constant(rw, op, h3, false);
        } else if !unknown {
            let dims = mask.mask_dim_sizes[pos.len()..].to_vec();
            let result_ty = r.result;
            rw.replace_with(op, &vector::CreateMaskOp { mask_dim_sizes: dims, result: result_ty, ..Default::default() });
        } else {
            return false;
        }
        true
    }
}

/// `extract(constant_mask)` → 全假常量（位置在界外）、剩下维的 `constant_mask`，或标量 `true`。MLIR `ExtractOpFromConstantMask`
struct ExtractOpFromConstantMask;

impl<'a> Rule<'a> for ExtractOpFromConstantMask {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(mask) = rw.ssa().value(r.source).defining::<vector::ConstantMaskOp>() else { return false };
        let (Some(pos), Some(bounds), Some(shape)) = (Const::ints_of(ctx, r.static_position), Const::ints_of(ctx, mask.mask_dim_sizes), Shaped::dims_of(mask.result, ctx)) else { return false };
        for (i, &p) in pos.iter().enumerate() {
            if p == i64::MIN {
                if bounds[i] == shape[i] {
                    continue;
                }
                return false;
            }
            if p >= bounds[i] {
                let h2 = r.result.clone();
                bool_constant(rw, op, h2, false);
                return true;
            }
        }
        if Shaped::of(r.result, ctx).is_some() {
            let result_ty = r.result;
            rw.replace_with(op, &vector::ConstantMaskOp { mask_dim_sizes: ctx.dense_i64(&bounds[pos.len()..]), result: result_ty, ..Default::default() });
        } else {
            let h1 = r.result.clone();
            bool_constant(rw, op, h1, true);
        }
        true
    }
}

/// 元素个数不变、位置全为 0 的 `extract` → `shape_cast`。MLIR `ExtractToShapeCast`
struct ExtractToShapeCast;

impl<'a> Rule<'a> for ExtractToShapeCast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if Shaped::of(r.result, ctx).is_none() || ctx.element_count(rw.ssa().value(r.source).ty()) != ctx.element_count(r.result) {
            return false;
        }
        if !r.dynamic_position.is_empty() || !Const::ints_of(ctx, r.static_position).is_some_and(|p| p.iter().all(|&x| x == 0)) {
            return false;
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::ShapeCastOp { source: r.source, result: result_ty, ..Default::default() });
        true
    }
}

/// `extract(insert(s, v, p), q)`：`q` 是 `p` 的真前缀、余下各维都是 1 → `shape_cast(s)` 或 `broadcast(s)`。MLIR `FoldExtractFromInsertUnitDim`
struct FoldExtractFromInsertUnitDim;

impl<'a> Rule<'a> for FoldExtractFromInsertUnitDim {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(ins) = rw.ssa().value(r.source).defining::<vector::InsertOp>() else { return false };
        if !r.dynamic_position.is_empty() || !ins.dynamic_position.is_empty() {
            return false;
        }
        let (Some(ep), Some(ip), Some(shape)) = (Const::ints_of(ctx, r.static_position), Const::ints_of(ctx, ins.static_position), Shaped::dims_of(rw.ssa().value(r.source).ty(), ctx)) else { return false };
        if ep.len() >= ip.len() || ep[..] != ip[..ep.len()] || shape[ep.len()..].iter().any(|&d| d != 1) {
            return false;
        }
        if Shaped::of(rw.ssa().value(ins.value_to_store).ty(), ctx).is_some() {
            let result_ty = r.result;
            rw.replace_with(op, &vector::ShapeCastOp { source: ins.value_to_store, result: result_ty, ..Default::default() });
        } else {
            let vector_ty = r.result;
            rw.replace_with(op, &vector::BroadcastOp { source: ins.value_to_store, vector: vector_ty, ..Default::default() });
        }
        true
    }
}

/// `extract(shape_cast(x))` 元素个数同 `x` → `shape_cast(x)`。MLIR `foldExtractFromShapeCastToShapeCast`
struct ExtractFromShapeCastToShapeCast;

impl<'a> Rule<'a> for ExtractFromShapeCastToShapeCast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(sc) = rw.ssa().value(r.source).defining::<vector::ShapeCastOp>() else { return false };
        if Shaped::of(r.result, ctx).is_none() || ctx.element_count(rw.ssa().value(sc.source).ty()) != ctx.element_count(r.result) {
            return false;
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::ShapeCastOp { source: sc.source, result: result_ty, ..Default::default() });
        true
    }
}

/// 从 `from_elements` 取子向量 → 更小的 `from_elements`。MLIR `foldExtractFromFromElements`
struct ExtractFromFromElements;

impl<'a> Rule<'a> for ExtractFromFromElements {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(fe) = rw.ssa().value(r.source).defining::<vector::FromElementsOp>() else { return false };
        let (Some(res), Some(input)) = (Shaped::dims_of(r.result, ctx), Shaped::dims_of(fe.dest, ctx)) else { return false };
        if !r.dynamic_position.is_empty() || Shaped::of(r.result, ctx).is_none() || Shaped::vector(r.result, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) || Shaped::vector(fe.dest, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) {
            return false;
        }
        let Some(mut first) = Const::ints_of(ctx, r.static_position) else { return false };
        first.resize(first.len() + res.len(), 0);
        let (mut flat, mut stride) = (0i64, 1i64);
        for i in (0..input.len()).rev() {
            flat += first[i] * stride;
            stride *= input[i];
        }
        let n: i64 = res.iter().product();
        let Some(elements) = fe.elements.get(flat as usize..(flat + n) as usize) else { return false };
        let dest_ty = r.result;
        rw.replace_with(op, &vector::FromElementsOp { elements: elements.to_vec(), dest: dest_ty, ..Default::default() });
        true
    }
}

/// 置换不改变非单位维（不可伸缩的 1 不算）的先后（MLIR `isOrderPreserving`）
fn order_preserving(ctx: &Context, perm: &[i64], src: Ty) -> bool {
    let Some(shape) = Shaped::of(src, ctx).and_then(|s| s.shape) else { return false };
    let mut current = 0i64;
    for &p in perm {
        if !matches!(usize::try_from(p).ok().and_then(|i| shape.get(i)), Some(Dim::Static(1))) {
            if p < current {
                return false;
            }
            current = p;
        }
    }
    true
}

/// `transpose(create_mask / constant_mask)` → 界按置换重排的 mask。MLIR `FoldTransposeCreateMask`
struct FoldTransposeCreateMask;

impl<'a> Rule<'a> for FoldTransposeCreateMask {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(perm) = Const::ints_of(ctx, r.permutation) else { return false };
        let permute = |v: &[ValueId]| perm.iter().map(|&p| v[p as usize]).collect::<Vec<_>>();
        if let Some(m) = rw.ssa().value(r.vector).defining::<vector::CreateMaskOp>() {
            let result_ty = r.result;
            rw.replace_with(op, &vector::CreateMaskOp { mask_dim_sizes: permute(&m.mask_dim_sizes), result: result_ty, ..Default::default() });
            return true;
        }
        let Some(m) = rw.ssa().value(r.vector).defining::<vector::ConstantMaskOp>() else { return false };
        let Some(b) = Const::ints_of(ctx, m.mask_dim_sizes) else { return false };
        let nb: Vec<i64> = perm.iter().map(|&p| b[p as usize]).collect();
        let result_ty = r.result;
        rw.replace_with(op, &vector::ConstantMaskOp { mask_dim_sizes: ctx.dense_i64(&nb), result: result_ty, ..Default::default() });
        true
    }
}

/// `transpose(shape_cast(x))`（保序置换）→ `shape_cast(x)`。MLIR `FoldTransposeShapeCast`
struct FoldTransposeShapeCast;

impl<'a> Rule<'a> for FoldTransposeShapeCast {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(sc) = rw.ssa().value(r.vector).defining::<vector::ShapeCastOp>() else { return false };
        if !Const::ints_of(ctx, r.permutation).is_some_and(|p| order_preserving(ctx, &p, rw.ssa().value(r.vector).ty())) {
            return false;
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::ShapeCastOp { source: sc.source, result: result_ty, ..Default::default() });
        true
    }
}

/// `transpose(transpose(x))` → 一个 `transpose(x)`（置换合成）。MLIR `TransposeFolder`
struct TransposeFolder;

impl<'a> Rule<'a> for TransposeFolder {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(parent) = rw.ssa().value(r.vector).defining::<vector::TransposeOp>() else { return false };
        let (Some(p1), Some(p2)) = (Const::ints_of(ctx, parent.permutation), Const::ints_of(ctx, r.permutation)) else { return false };
        let perm: Vec<i64> = p2.iter().map(|&i| p1[i as usize]).collect();
        let result_ty = r.result;
        rw.replace_with(op, &vector::TransposeOp { vector: parent.vector, permutation: ctx.dense_i64(&perm), result: result_ty, ..Default::default() });
        true
    }
}

/// `transpose(splat(v))` → `broadcast(v)`。MLIR `FoldTransposeSplat`
struct FoldTransposeSplat;

impl<'a> Rule<'a> for FoldTransposeSplat {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = scalar_splat_source(rw, r.vector) else { return false };
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: s, vector: vector_ty, ..Default::default() });
        true
    }
}

/// `transpose(from_elements)` → 元素重排后的 `from_elements`。MLIR `FoldTransposeFromElements`
struct FoldTransposeFromElements;

impl<'a> Rule<'a> for FoldTransposeFromElements {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(fe) = rw.ssa().value(r.vector).defining::<vector::FromElementsOp>() else { return false };
        let (Some(perm), Some(src), Some(dst)) = (Const::ints_of(ctx, r.permutation), Shaped::dims_of(fe.dest, ctx), Shaped::dims_of(r.result, ctx)) else { return false };
        let rank = src.len();
        let mut inv = alloc::vec![0usize; rank];
        for (i, &p) in perm.iter().enumerate() {
            inv[p as usize] = i;
        }
        let n: i64 = dst.iter().product();
        let mut elements = Vec::with_capacity(n as usize);
        for lin in 0..n {
            // 结果的多维下标
            let mut idx = alloc::vec![0i64; rank];
            let mut rest = lin;
            for d in (0..rank).rev() {
                idx[d] = rest % dst[d];
                rest /= dst[d];
            }
            let flat = (0..rank).fold(0i64, |acc, j| acc * src[j] + idx[inv[j]]);
            elements.push(fe.elements[flat as usize]);
        }
        let dest_ty = r.result;
        rw.replace_with(op, &vector::FromElementsOp { elements, dest: dest_ty, ..Default::default() });
        true
    }
}

/// `transpose(broadcast(x))`：置换只在 broadcast 的各组内部 → `broadcast(x)`。MLIR `FoldTransposeBroadcast`
struct FoldTransposeBroadcast;

impl<'a> Rule<'a> for FoldTransposeBroadcast {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.vector).defining::<vector::BroadcastOp>() else { return false };
        if let Some(input) = Shaped::dims_of(rw.ssa().value(b.source).ty(), ctx) {
            let (Some(perm), Some(out)) = (Const::ints_of(ctx, r.permutation), Shaped::dims_of(r.result, ctx)) else { return false };
            let delta = out.len() - input.len();
            let mut low = 0usize;
            for i in 0..input.len() {
                if input[i] != 1 || (i != 0 && input[i - 1] != 1) {
                    let high = i + delta;
                    if (low..high).any(|k| perm[k] < low as i64 || perm[k] >= high as i64) {
                        return false;
                    }
                    low = high;
                }
            }
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: b.source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// `shape_cast(create_mask / constant_mask)` 只去掉末尾值为 1 的单位维 → 更低维的 mask。MLIR `ShapeCastCreateMaskFolderTrailingOneDim`
struct ShapeCastCreateMaskFolderTrailingOneDim;

impl<'a> Rule<'a> for ShapeCastCreateMaskFolderTrailingOneDim {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src_ty = rw.ssa().value(r.source).ty();
        let (Some(src), Some(res)) = (Shaped::of(src_ty, ctx).and_then(|s| s.shape), Shaped::of(r.result, ctx).and_then(|s| s.shape)) else { return false };
        let mut keep = src.len();
        while keep > 0 && src[keep - 1] == Dim::Static(1) {
            keep -= 1;
        }
        let keep = keep.max(1).min(src.len());
        if src[..keep] != res[..] || src.len() == res.len() {
            return false;
        }
        if let Some(m) = rw.ssa().value(r.source).defining::<vector::CreateMaskOp>() {
            if m.mask_dim_sizes[keep..].iter().any(|&v| rw.ssa().value(v).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)) != Some(1)) {
                return false;
            }
            let result_ty = r.result;
            rw.replace_with(op, &vector::CreateMaskOp { mask_dim_sizes: m.mask_dim_sizes[..keep].to_vec(), result: result_ty, ..Default::default() });
            return true;
        }
        let Some(m) = rw.ssa().value(r.source).defining::<vector::ConstantMaskOp>() else { return false };
        let Some(b) = Const::ints_of(ctx, m.mask_dim_sizes) else { return false };
        if b[keep..].iter().any(|&x| x != 1) {
            return false;
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::ConstantMaskOp { mask_dim_sizes: ctx.dense_i64(&b[..keep]), result: result_ty, ..Default::default() });
        true
    }
}

/// broadcast 把源的单位维拉伸的倍数（MLIR `getBroadcastStretchingFactor`）
fn stretching(src: &[i64], dst: &[i64]) -> i64 {
    let lead = dst.len() - src.len();
    src.iter().enumerate().filter(|&(i, &s)| s == 1 && dst[lead + i] != 1).map(|(i, _)| dst[lead + i]).product()
}

/// `shape_cast(broadcast(x))` → `broadcast(x)`（`x` 是标量，或能直接 broadcast 到结果且拉伸倍数相同）。MLIR `ShapeCastBroadcastFolder`
struct ShapeCastBroadcastFolder;

impl<'a> Rule<'a> for ShapeCastBroadcastFolder {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.source).defining::<vector::BroadcastOp>() else { return false };
        let src_ty = rw.ssa().value(b.source).ty();
        if let Some(src) = Shaped::dims_of(src_ty, ctx) {
            let (Some(dst), Some(bc)) = (Shaped::dims_of(r.result, ctx), Shaped::dims_of(b.vector, ctx)) else { return false };
            if !broadcastable(ctx, src_ty, r.result) {
                return false;
            }
            if src.iter().product::<i64>() != 1 && stretching(&src, &dst) != stretching(&src, &bc) {
                return false;
            }
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: b.source, vector: vector_ty, ..Default::default() });
        true
    }
}

/// `shape_cast(from_elements)` → 结果类型的 `from_elements`。MLIR `FoldShapeCastOfFromElements`
struct FoldShapeCastOfFromElements;

impl<'a> Rule<'a> for FoldShapeCastOfFromElements {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(fe) = rw.ssa().value(r.source).defining::<vector::FromElementsOp>() else { return false };
        let dest_ty = r.result;
        rw.replace_with(op, &vector::FromElementsOp { elements: fe.elements, dest: dest_ty, ..Default::default() });
        true
    }
}

/// 插入的向量与目标元素个数相同 → `broadcast`。MLIR `InsertToBroadcast`
struct InsertToBroadcast;

impl<'a> Rule<'a> for InsertToBroadcast {
    type Root = vector::InsertOp;

    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let src = rw.ssa().value(r.value_to_store).ty();
        if Shaped::of(src, ctx).is_none() || ctx.element_count(src) != ctx.element_count(r.result) {
            return false;
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: r.value_to_store, vector: vector_ty, ..Default::default() });
        true
    }
}

/// `insert(splat(v), splat(v))` → `broadcast(v)`。MLIR `InsertSplatToSplat`
struct InsertSplatToSplat;

impl<'a> Rule<'a> for InsertSplatToSplat {
    type Root = vector::InsertOp;

    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = scalar_splat_source(rw, r.value_to_store) else { return false };
        if scalar_splat_source(rw, r.dest) != Some(s) {
            return false;
        }
        let vector_ty = r.result;
        rw.replace_with(op, &vector::BroadcastOp { source: s, vector: vector_ty, ..Default::default() });
        true
    }
}

/// 一串静态位置的 `insert` 把目标的每个元素都写满了 → `from_elements`（向量插入值经 `to_elements` 拆开）。
/// 链尾（结果不再被插入）才做；链中间的 insert 只能有一处用。MLIR `InsertChainFullyInitialized`
struct InsertChainFullyInitialized;

impl<'a> Rule<'a> for InsertChainFullyInitialized {
    type Root = vector::InsertOp;

    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(shape) = Shaped::dims_of(r.result, ctx) else { return false };
        if Shaped::vector(r.result, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) {
            return false;
        }
        let res = rw.ssa().op(op).results()[0];
        if rw.ssa().value(res).uses().iter().any(|u| rw.ssa().op(u.op).get::<vector::InsertOp>().is_some_and(|i| i.dest == res)) {
            return false;
        }
        let mut chain = alloc::vec![r.clone()];
        loop {
            let cur = chain.last().unwrap();
            if !cur.dynamic_position.is_empty() {
                return false;
            }
            let Some(next) = rw.ssa().value(cur.dest).defining::<vector::InsertOp>() else { break };
            if rw.ssa().value(cur.dest).uses().len() != 1 {
                return false;
            }
            chain.push(next);
        }
        let n: i64 = shape.iter().product();
        let mut init = alloc::vec![false; n as usize];
        let mut count = 0;
        let mut pending = Vec::new();
        for ins in &chain {
            let Some(pos) = Const::ints_of(ctx, ins.static_position) else { return false };
            if pos.contains(&-1) {
                return false;
            }
            let begin = (0..shape.len()).fold(0i64, |acc, d| acc * shape[d] + pos.get(d).copied().unwrap_or(0));
            let size = ctx.element_count(rw.ssa().value(ins.value_to_store).ty()).map_or(1, |c| c as i64);
            for i in begin..begin + size {
                if !init[i as usize] {
                    init[i as usize] = true;
                    count += 1;
                }
            }
            pending.push((begin, size, ins.value_to_store));
            if count == n {
                break;
            }
        }
        if count != n {
            return false;
        }
        let mut elements = alloc::vec![ValueId::default(); n as usize];
        for &(begin, size, v) in pending.iter().rev() {
            let ty = rw.ssa().value(v).ty();
            if Shaped::of(ty, ctx).is_none() {
                elements[begin as usize] = v;
                continue;
            }
            let elements_ty: Vec<Ty> = (&alloc::vec![ctx.elem(ty).clone(); size as usize]).iter().map(|t| t).copied().collect();
            let elements_ty: Vec<Ty> = (&elements_ty).iter().map(|t| *t).collect();
            let te = rw.create(&vector::ToElementsOp { source: v, elements: elements_ty, ..Default::default() }, op);
            for k in 0..size as usize {
                elements[begin as usize + k] = rw.ssa().op(te).results()[k];
            }
        }
        let dest_ty = r.result;
        rw.replace_with(op, &vector::FromElementsOp { elements, dest: dest_ty, ..Default::default() });
        true
    }
}

/// 元素全相同的 `from_elements` → `broadcast`。MLIR `rewriteFromElementsAsBroadcast`
struct FromElementsAsBroadcast;

impl<'a> Rule<'a> for FromElementsAsBroadcast {
    type Root = vector::FromElementsOp;

    fn rewrite(&self, r: &vector::FromElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(&first) = r.elements.first() else { return false };
        if r.elements.iter().any(|&v| v != first) {
            return false;
        }
        let vector_ty = r.dest;
        rw.replace_with(op, &vector::BroadcastOp { source: first, vector: vector_ty, ..Default::default() });
        true
    }
}

/// 元素按顺序取自同一向量的一段连续后缀 → `shape_cast(extract)`。MLIR `FromElementsToShapeCast`
struct FromElementsToShapeCast;

impl<'a> Rule<'a> for FromElementsToShapeCast {
    type Root = vector::FromElementsOp;

    fn rewrite(&self, r: &vector::FromElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let n = r.elements.len() as i64;
        if n == 1 {
            return false;
        }
        let mut source = None;
        let mut combined = Vec::new();
        let mut expected: Vec<i64> = Vec::new();
        let mut shape = Vec::new();
        for (i, &el) in r.elements.iter().enumerate() {
            let Some(e) = rw.ssa().value(el).defining::<vector::ExtractOp>() else { return false };
            if i == 0 {
                source = Some(e.source);
            } else if source != Some(e.source) {
                return false;
            }
            let Some(pos) = Const::ints_of(ctx, e.static_position) else { return false };
            if !e.dynamic_position.is_empty() || pos.contains(&i64::MIN) {
                return false;
            }
            if i == 0 {
                let Some(s) = Shaped::dims_of(rw.ssa().value(e.source).ty(), ctx) else { return false };
                shape = s;
                let rank = pos.len();
                let (mut suffix, mut index) = (1i64, rank);
                while index > 0 && pos[index - 1] == 0 && suffix < n {
                    suffix *= shape[index - 1];
                    index -= 1;
                }
                if suffix != n {
                    return false;
                }
                expected = pos.clone();
                combined = pos[..index].to_vec();
            } else if expected != pos {
                return false;
            }
            for d in (0..expected.len()).rev() {
                expected[d] += 1;
                if expected[d] < shape[d] {
                    break;
                }
                expected[d] = 0;
            }
        }
        let Some(source) = source else { return false };
        let src_ty = rw.ssa().value(source).ty();
        // `createOrFold`：位置为空时 extract 就是源本身
        let extracted = if combined.is_empty() {
            source
        } else {
            let k = combined.len();
            let rest = &shape[k..];
            let ty = ctx.vector(rest, ctx.elem(src_ty).clone());
            let result_ty = ty;
            let e = rw.create(&vector::ExtractOp { source, static_position: ctx.dense_i64(&combined), result: result_ty, ..Default::default() }, op);
            rw.ssa().op(e).results()[0]
        };
        let result_ty = r.dest;
        rw.replace_with(op, &vector::ShapeCastOp { source: extracted, result: result_ty, ..Default::default() });
        true
    }
}

/// `to_elements(broadcast(向量 x))` → 由 `to_elements(x)` 的结果按 broadcast 的下标对应取。MLIR `ToElementsOfBroadcast`
struct ToElementsOfBroadcast;

impl<'a> Rule<'a> for ToElementsOfBroadcast {
    type Root = vector::ToElementsOp;

    fn rewrite(&self, r: &vector::ToElementsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(b) = rw.ssa().value(r.source).defining::<vector::BroadcastOp>() else { return false };
        let src_ty = rw.ssa().value(b.source).ty();
        let (Some(src), Some(dst)) = (Shaped::dims_of(src_ty, ctx), Shaped::dims_of(b.vector, ctx)) else { return false };
        let count: i64 = src.iter().product();
        let elements_ty: Vec<Ty> = (&alloc::vec![ctx.elem(src_ty).clone(); count as usize]).iter().map(|t| t).copied().collect();
        let elements_ty: Vec<Ty> = (&elements_ty).iter().map(|t| *t).collect();
        let te = rw.create(&vector::ToElementsOp { source: b.source, elements: elements_ty, ..Default::default() }, op);
        let (dr, sr) = (dst.len(), src.len());
        let total: i64 = dst.iter().product();
        let mut out = Vec::with_capacity(total as usize);
        for lin in 0..total {
            let mut idx = alloc::vec![0i64; dr];
            let mut rest = lin;
            for d in (0..dr).rev() {
                idx[d] = rest % dst[d];
                rest /= dst[d];
            }
            let flat = (0..sr).fold(0i64, |acc, k| acc * src[k] + if src[k] == 1 { 0 } else { idx[dr - sr + k] });
            out.push(rw.ssa().op(te).results()[flat as usize]);
        }
        rw.replace(op, &out);
        true
    }
}

/// `op` 被 `vector.mask` 包着时（mask op，遮罩）
pub(crate) fn masking(rw: &Rewriter<'_, '_>, op: OpId) -> Option<(OpId, ValueId)> {
    let p = rw.ssa().op(op).parent_op()?;
    let m = rw.ssa().op(p).get::<vector::MaskOp>()?;
    Some((p, m.mask))
}

/// 在 `before` 前建 `extract v[0, ..]`（取第一个元素，MLIR 只给源的 `ExtractOp::build`）
fn extract_first(rw: &mut Rewriter<'_, '_>, v: ValueId, before: OpId) -> ValueId {
    let ctx = rw.ctx();
    let ty = rw.ssa().value(v).ty();
    let rank = Shaped::dims_of(ty, ctx).map_or(0, |d| d.len());
    let result_ty = ctx.elem(ty);
    let e = rw.create(&vector::ExtractOp { source: v, static_position: ctx.dense_i64(&alloc::vec![0; rank]), result: result_ty, ..Default::default() }, before);
    rw.ssa().op(e).results()[0]
}

/// 按合并方式 `kind`（`#vector.kind<..>` 的名字）建 `lhs ⊕ rhs`；有遮罩时再 `select(mask, 结果, rhs)`（MLIR `makeArithReduction`）
pub(crate) fn combine(rw: &mut Rewriter<'_, '_>, kind: &str, lhs: ValueId, rhs: ValueId, fastmath: Option<Attr>, mask: Option<ValueId>, before: OpId) -> Option<ValueId> {
    let ctx = rw.ctx();
    let ty_id = rw.ssa().value(lhs).ty();
    let ty = rw.ssa().value(lhs).ty().clone();
    let float = matches!(ctx.ty_data(ctx.elem(ty)), TypeData::Float(_));
    let result = ty.clone();
    let o = match (kind, float) {
        ("add", false) => rw.create(&arith::AddI { lhs, rhs, result: result, ..Default::default() }, before),
        ("add", true) => rw.create(&arith::AddF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        ("mul", false) => rw.create(&arith::MulI { lhs, rhs, result: result, ..Default::default() }, before),
        ("mul", true) => rw.create(&arith::MulF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        ("and", false) => rw.create(&arith::AndI { lhs, rhs, result: result, ..Default::default() }, before),
        ("or", false) => rw.create(&arith::OrI { lhs, rhs, result: result, ..Default::default() }, before),
        ("xor", false) => rw.create(&arith::XOrI { lhs, rhs, result: result, ..Default::default() }, before),
        ("maxsi", false) => rw.create(&arith::MaxSI { lhs, rhs, result: result, ..Default::default() }, before),
        ("minsi", false) => rw.create(&arith::MinSI { lhs, rhs, result: result, ..Default::default() }, before),
        ("maxui", false) => rw.create(&arith::MaxUI { lhs, rhs, result: result, ..Default::default() }, before),
        ("minui", false) => rw.create(&arith::MinUI { lhs, rhs, result: result, ..Default::default() }, before),
        ("maxnumf", true) => rw.create(&arith::MaxNumF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        ("minnumf", true) => rw.create(&arith::MinNumF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        ("maximumf", true) => rw.create(&arith::MaximumF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        ("minimumf", true) => rw.create(&arith::MinimumF { lhs, rhs, fastmath, result: result, ..Default::default() }, before),
        _ => return None,
    };
    let v = rw.ssa().op(o).results()[0];
    let Some(mask) = mask else { return Some(v) };
    let s = rw.create(&arith::Select { condition: mask, true_value: v, false_value: rhs, result: ty_id, ..Default::default() }, before);
    Some(rw.ssa().op(s).results()[0])
}

/// 合并方式的名字（`#vector.kind<add>` 的 `add`）
fn kind_name(k: Attr) -> Option<alloc::string::String> {
    k.case_of("vector.kind").map(alloc::string::String::from)
}

/// 只有一个元素的 `reduction` → 取出那个元素（再与 acc 合并）；被遮罩时整个 `vector.mask` 换掉。MLIR `ElideSingleElementReduction`
struct ElideSingleElementReduction;

impl<'a> Rule<'a> for ElideSingleElementReduction {
    type Root = vector::ReductionOp;

    fn rewrite(&self, r: &vector::ReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(dims) = Shaped::dims_of(rw.ssa().value(r.vector).ty(), ctx) else { return false };
        if dims.first().is_some_and(|&d| d != 1) || Shaped::vector(rw.ssa().value(r.vector).ty(), ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) {
            return false;
        }
        let Some(kind) = kind_name(&r.kind) else { return false };
        let (root, mask) = masking(rw, op).map_or((op, None), |(m, v)| (m, Some(v)));
        let mask = mask.map(|m| extract_first(rw, m, root));
        let mut result = extract_first(rw, r.vector, root);
        if let Some(&acc) = r.acc.first() {
            let Some(v) = combine(rw, &kind, result, acc, r.fastmath.clone(), mask, root) else { return false };
            result = v;
        }
        rw.replace(root, &[result]);
        true
    }
}

/// 归约的维都是 1 的 `multi_reduction` → `shape_cast`（或取元素）后与 acc 合并。MLIR `ElideUnitDimsInMultiDimReduction`
struct ElideUnitDimsInMultiDimReduction;

impl<'a> Rule<'a> for ElideUnitDimsInMultiDimReduction {
    type Root = vector::MultiDimReductionOp;

    fn rewrite(&self, r: &vector::MultiDimReductionOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let (Some(shape), Some(red)) = (Shaped::of(rw.ssa().value(r.source).ty(), ctx).and_then(|s| s.shape).map(<[Dim]>::to_vec), Const::ints_of(ctx, r.reduction_dims)) else { return false };
        if red.iter().any(|&d| shape.get(d as usize) != Some(&Dim::Static(1))) {
            return false;
        }
        let Some(kind) = kind_name(&r.kind) else { return false };
        let (root, mut mask) = masking(rw, op).map_or((op, None), |(m, v)| (m, Some(v)));
        let cast = if let Some(dst) = Shaped::of(r.dest, ctx).and_then(|s| s.shape) {
            if let Some(m) = mask {
                let dims: Vec<i64> = dst.iter().map(|d| match d {
                    Dim::Static(n) | Dim::Scalable(n) => n,
                    Dim::Dynamic => &Shaped::DYNAMIC,
                }).collect();
                let scal: Vec<bool> = dst.iter().map(|d| matches!(d, Dim::Scalable(_))).collect();
                let result_ty = ctx.scalable_vector(&dims, &scal, Ty::I1);
                let c = rw.create(&vector::ShapeCastOp { source: m, result: result_ty, ..Default::default() }, root);
                mask = Some(rw.ssa().op(c).results()[0]);
            }
            let result_ty = r.dest;
            let c = rw.create(&vector::ShapeCastOp { source: r.source, result: result_ty, ..Default::default() }, root);
            rw.ssa().op(c).results()[0]
        } else {
            mask = mask.map(|m| extract_first(rw, m, root));
            extract_first(rw, r.source, root)
        };
        let Some(v) = combine(rw, &kind, r.acc, cast, None, mask, root) else { return false };
        rw.replace(root, &[v]);
        true
    }
}

/// `vector.mask` 的 region 里只有终结符时交出的值
fn empty_mask_yield(rw: &Rewriter<'_, '_>, r: &vector::MaskOp) -> Option<Vec<ValueId>> {
    let b = *rw.ssa().region(r.mask_region).blocks().first()?;
    let mut ops = rw.ssa().block(b).ops();
    let y = ops.next()?;
    if ops.next().is_some() {
        return None;
    }
    Some(rw.ssa().op(y).get::<vector::YieldOp>()?.operands)
}

/// 空的 `vector.mask`：没有 passthru 时就是交出的值（MLIR `foldEmptyMaskOp`）；有 passthru、结果形状同遮罩时
/// → `select(mask, 交出的值, passthru)`（MLIR `CanonializeEmptyMaskOp`）
struct EmptyMaskOp;

impl<'a> Rule<'a> for EmptyMaskOp {
    type Root = vector::MaskOp;

    fn rewrite(&self, r: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(vals) = empty_mask_yield(rw, r) else { return false };
        let Some(&pass) = r.passthru.first() else {
            if vals.is_empty() {
                return false;
            }
            rw.replace(op, &vals);
            return true;
        };
        let mask_shape = Shaped::dims_of(rw.ssa().value(r.mask).ty(), ctx);
        if vals.len() != 1 || r.results.iter().map(|&t| t).any(|t| Shaped::of(t, ctx).is_none() || Shaped::dims_of(t, ctx) != mask_shape) {
            return false;
        }
        let result_ty = r.results[0];
        rw.replace_with(op, &arith::Select { condition: r.mask, true_value: vals[0], false_value: pass, result: result_ty, ..Default::default() });
        true
    }
}

/// 遮罩全真的 `vector.mask` → 被遮罩的 op 搬到外面（MLIR `MaskOp::fold` 的后半）
struct AllTrueMaskOp;

impl<'a> Rule<'a> for AllTrueMaskOp {
    type Root = vector::MaskOp;

    fn rewrite(&self, r: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if mask_format(rw.ssa(), r.mask) != Some(true) {
            return false;
        }
        let Some(&b) = rw.ssa().region(r.mask_region).blocks().first() else { return false };
        let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
        // 被遮罩的 op 是终结符之前唯一的 op
        if ops.len() != 2 {
            return false;
        }
        let mut map = mlircontext::Mapping::new();
        let c = rw.clone(ops[0], &mut map, mlircontext::At::Before(op));
        let res = rw.ssa().op(c).results().to_vec();
        rw.replace(op, &res);
        true
    }
}

/// 遮罩全假的 `gather` → passthru。MLIR `GatherFolder`
struct GatherFolder;

impl<'a> Rule<'a> for GatherFolder {
    type Root = vector::GatherOp;

    fn rewrite(&self, r: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if mask_format(rw.ssa(), r.mask) != Some(false) {
            return false;
        }
        rw.replace(op, &[r.pass_thru]);
        true
    }
}

/// 下标向量是 `0, 1, .., n-1`（常量或 `vector.step`，1 维、不可伸缩）
fn zero_based_contiguous(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let ctx = rw.ctx();
    let ty = rw.ssa().value(v).ty();
    let Some(dims) = Shaped::dims_of(ty, ctx) else { return false };
    if dims.len() != 1 || Shaped::vector(ty, ctx).is_some_and(|v| v.shape.is_some_and(|d| d.iter().any(|x| matches!(x, mlircontext::Dim::Scalable(_))))) {
        return false;
    }
    if rw.ssa().value(v).defining::<vector::StepOp>().is_some() {
        return true;
    }
    let Some(a) = rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), v) else { return false };
    let Some(k) = Const::of(ctx, a) else { return false };
    k.elements && (0..dims[0] as usize).all(|i| k.at(i).int().is_some_and(|x| x.signed() == i as i128))
}

/// 基址是 memref 且下标连续从 0 起的 `gather` → `maskedload`。MLIR `FoldContiguousGather`
struct FoldContiguousGather;

impl<'a> Rule<'a> for FoldContiguousGather {
    type Root = vector::GatherOp;

    fn rewrite(&self, r: &vector::GatherOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !Shaped::memref(rw.ssa().value(r.base).ty(), ctx).is_some() || !zero_based_contiguous(rw, r.indices) {
            return false;
        }
        let result_ty = r.result;
        rw.replace_with(op, &vector::MaskedLoadOp { base: r.base, indices: r.offsets.clone(), mask: r.mask, pass_thru: r.pass_thru, result: result_ty, ..Default::default() });
        true
    }
}

/// 遮罩全假的 `scatter`：memref 上删掉，tensor 上就是基址。MLIR `ScatterFolder`
struct ScatterFolder;

impl<'a> Rule<'a> for ScatterFolder {
    type Root = vector::ScatterOp;

    fn rewrite(&self, r: &vector::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if mask_format(rw.ssa(), r.mask) != Some(false) {
            return false;
        }
        if r.result.is_empty() {
            rw.erase(op);
        } else {
            rw.replace(op, &[r.base]);
        }
        true
    }
}

/// 基址是 memref 且下标连续从 0 起的 `scatter` → `maskedstore`。MLIR `FoldContiguousScatter`
struct FoldContiguousScatter;

impl<'a> Rule<'a> for FoldContiguousScatter {
    type Root = vector::ScatterOp;

    fn rewrite(&self, r: &vector::ScatterOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if !Shaped::memref(rw.ssa().value(r.base).ty(), ctx).is_some() || !zero_based_contiguous(rw, r.indices) {
            return false;
        }
        rw.create(&vector::MaskedStoreOp { base: r.base, indices: r.offsets.clone(), mask: r.mask, value_to_store: r.value_to_store, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

/// `interleave(deinterleave(x)#0, deinterleave(x)#1)` → `x`。MLIR `InterleaveDeinterleaveFolder`
struct InterleaveDeinterleaveFolder;

impl<'a> Rule<'a> for InterleaveDeinterleaveFolder {
    type Root = vector::InterleaveOp;

    fn rewrite(&self, r: &vector::InterleaveOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(d) = rw.ssa().value(r.lhs).defining_op() else { return false };
        let Some(de) = rw.ssa().op(d).get::<vector::DeinterleaveOp>() else { return false };
        if rw.ssa().op(d).results() != [r.lhs, r.rhs] {
            return false;
        }
        rw.replace(op, &[de.source]);
        true
    }
}


/// 遮罩全真的 `maskedload` → `load`；全假 → passthru。MLIR `MaskedLoadFolder`
struct MaskedLoadFolder;

impl<'a> Rule<'a> for MaskedLoadFolder {
    type Root = vector::MaskedLoadOp;

    fn rewrite(&self, r: &vector::MaskedLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match mask_format(rw.ssa(), r.mask) {
            Some(true) => {
                let result_ty = r.result;
                rw.replace_with(op, &vector::LoadOp { base: r.base, indices: r.indices.clone(), result: result_ty, ..Default::default() });
            }
            Some(false) => rw.replace(op, &[r.pass_thru]),
            None => return false,
        }
        true
    }
}

/// 遮罩全真的 `expandload` → `load`；全假 → passthru。MLIR `ExpandLoadFolder`
struct ExpandLoadFolder;

impl<'a> Rule<'a> for ExpandLoadFolder {
    type Root = vector::ExpandLoadOp;

    fn rewrite(&self, r: &vector::ExpandLoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match mask_format(rw.ssa(), r.mask) {
            Some(true) => {
                let result_ty = r.result;
                rw.replace_with(op, &vector::LoadOp { base: r.base, indices: r.indices.clone(), result: result_ty, ..Default::default() });
            }
            Some(false) => rw.replace(op, &[r.pass_thru]),
            None => return false,
        }
        true
    }
}

/// 遮罩全真的 `maskedstore` → `store`；全假 → 删掉。MLIR `MaskedStoreFolder`
struct MaskedStoreFolder;

impl<'a> Rule<'a> for MaskedStoreFolder {
    type Root = vector::MaskedStoreOp;

    fn rewrite(&self, r: &vector::MaskedStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match mask_format(rw.ssa(), r.mask) {
            Some(true) => {
                rw.create(&vector::StoreOp { value_to_store: r.value_to_store, base: r.base, indices: r.indices.clone(), ..Default::default() }, op);
                rw.erase(op);
            }
            Some(false) => rw.erase(op),
            None => return false,
        }
        true
    }
}

/// 遮罩全真的 `compressstore` → `store`；全假 → 删掉。MLIR `CompressStoreFolder`
struct CompressStoreFolder;

impl<'a> Rule<'a> for CompressStoreFolder {
    type Root = vector::CompressStoreOp;

    fn rewrite(&self, r: &vector::CompressStoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match mask_format(rw.ssa(), r.mask) {
            Some(true) => {
                rw.create(&vector::StoreOp { value_to_store: r.value_to_store, base: r.base, indices: r.indices.clone(), ..Default::default() }, op);
                rw.erase(op);
            }
            Some(false) => rw.erase(op),
            None => return false,
        }
        true
    }
}

/// `cmpi(step, 常量 c)` 结果恒定时 → 全真 / 全假常量（`ult`/`uge`：n ≤ c；`ule`/`ugt`：n-1 ≤ c；`eq`/`ne`：n ≤ c）。
/// 只看 step 在左边的比较。MLIR `StepCompareFolder`
struct StepCompareFolder;

impl<'a> Rule<'a> for StepCompareFolder {
    type Root = vector::StepOp;

    fn rewrite(&self, r: &vector::StepOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        use mlirformat::dialects::arith::CmpIPredicate as P;
        let Some(n) = ctx.element_count(r.result).map(|n| n as i64) else { return false };
        let step = rw.ssa().op(op).results()[0];
        let uses: Vec<_> = rw.ssa().value(step).uses().to_vec();
        for u in uses {
            if u.index != 0 {
                continue;
            }
            let Some(cmp) = rw.ssa().op(u.op).get::<arith::CmpI>() else { continue };
            let Some(c) = rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), cmp.rhs).and_then(|a| Const::of(ctx, a).filter(|k| k.is_splat()).and_then(|k| k.values[0].int())).and_then(|x| i64::try_from(x.signed()).ok()) else { continue };
            let splat = match cmp.predicate {
                P::ult | P::uge if n <= c => cmp.predicate == P::ult,
                P::ule | P::ugt if n - 1 <= c => cmp.predicate == P::ule,
                P::eq | P::ne if n <= c => cmp.predicate == P::ne,
                _ => continue,
            };
            let cmp_ty = cmp.result.clone();
            if Shaped::of(cmp_ty, ctx).is_none() {
                continue;
            }
            let k = Const { ty: cmp_ty.clone(), values: alloc::vec![Scalar::Int(ApInt::new(1, i128::from(splat)))], elements: true };
            let h_result = cmp_ty;
            let o = rw.create_at(&arith::Constant { value: k.into_attr(ctx), result: h_result, ..Default::default() }, mlircontext::At::After(u.op));
            let v = rw.ssa().op(o).results()[0];
            rw.replace(u.op, &[v]);
            return true;
        }
        false
    }
}

/// 同一 tensor 上后写覆盖前写（下标、遮罩、类型、映射都相同）：前写没用，后写直接写进前写的基址；
/// 中间隔着只有一处用、下标不相交的写也行（改最靠前的那个的基址）。MLIR `FoldWaw`
struct FoldWaw;

impl<'a> Rule<'a> for FoldWaw {
    type Root = vector::TransferWriteOp;

    fn rewrite(&self, r: &vector::TransferWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let base_ty = rw.ssa().value(r.base).ty();
        if Shaped::tensor(base_ty, ctx).is_none() {
            return false;
        }
        let vty = rw.ssa().value(r.value_to_store).ty();
        let (mut modify, mut modify_op) = (r.clone(), op);
        let mut cur = r.base;
        while let Some(d) = rw.ssa().value(cur).defining_op() {
            let Some(w) = rw.ssa().op(d).get::<vector::TransferWriteOp>() else { break };
            if w.indices == r.indices && w.mask == r.mask && rw.ssa().value(w.value_to_store).ty() == vty && w.permutation_map == r.permutation_map {
                modify.base = w.base;
                rw.update(modify_op, &modify);
                return true;
            }
            if rw.ssa().value(w.value_to_store).ty() != vty || !disjoint_constant_indices(rw, &w.indices, &r.indices, vty, base_ty) || rw.ssa().value(cur).uses().len() != 1 {
                break;
            }
            (modify, modify_op) = (w.clone(), d);
            cur = w.base;
        }
        false
    }
}

/// 两个 transfer 的下标肯定不相交（只看常量下标，MLIR `isDisjointTransferIndices` 不查值域的部分）
fn disjoint_constant_indices(rw: &Rewriter<'_, '_>, a: &[ValueId], b: &[ValueId], vector: Ty, base: Ty) -> bool {
    let ctx = rw.ctx();
    let Some(vshape) = Shaped::dims_of(vector, ctx) else { return false };
    let Some(lead) = Shaped::dims_of(base, ctx).map(|d| d.len()).and_then(|n| n.checked_sub(vshape.len())) else { return false };
    for (i, (&x, &y)) in a.iter().zip(b).enumerate() {
        let (Some(cx), Some(cy)) = (rw.ssa().value(x).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx)), rw.ssa().value(y).defining::<arith::Constant>().and_then(|c| c.as_i64(ctx))) else { continue };
        if i < lead {
            if cx != cy {
                return true;
            }
        } else if (cx - cy).abs() >= vshape[i - lead] {
            return true;
        }
    }
    false
}
