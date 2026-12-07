//! vector 方言的规范化规则（MLIR `VectorOps.cpp` 的各 `getCanonicalizationPatterns`）。

use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Dim, IntoStatic, OpId, Scalar, Type, ValueId};
use mlirformat::dialects::{arith, ub, vector};

use super::{Rewriter, Rule, RuleTable};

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
        .add(InsertChainFullyInitialized);
}

/// 值 `v` 是整数常量（标量）时的值
fn int_constant(rw: &Rewriter<'_, '_>, v: mlircontext::ValueId) -> Option<i64> {
    let a = rw.constant(v)?;
    let k = Const::try_from(&a).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

/// `create_mask` 的各维大小都是常量 → `constant_mask`（截到 `[0, 维长]`，有一维为 0 则全为 0）。
/// 可伸缩维只接受 ≤ 0 的常量（全假）。MLIR `CreateMaskFolder`（vscale 倍数的情形未做）
struct CreateMaskFolder;

impl<'a> Rule<'a> for CreateMaskFolder {
    type Root = vector::CreateMaskOp;

    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let shape: Vec<Dim> = match r.result.shape() {
            Some([]) | None => alloc::vec![Dim::Static(1)],
            Some(s) => s.to_vec(),
        };
        let mut dims = Vec::with_capacity(r.mask_dim_sizes.len());
        for (i, &v) in r.mask_dim_sizes.iter().enumerate() {
            let Some(n) = int_constant(rw, v) else { return false };
            let (size, scalable) = match shape.get(i) {
                Some(Dim::Static(k)) => (*k, false),
                Some(Dim::Scalable(k)) => (*k, true),
                _ => return false,
            };
            if scalable && n >= 0 {
                return false;
            }
            dims.push(n.clamp(0, size));
        }
        if dims.contains(&0) {
            dims.iter_mut().for_each(|d| *d = 0);
        }
        let m = rw.create(
            &vector::ConstantMaskOp {
                mask_dim_sizes: Attribute::dense_i64(&dims),
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(m, 0);
        rw.replace(op, &[v]);
        true
    }
}

/// `extract_strided_slice` 的（偏移，大小），步长不全为 1 时 `None`（MLIR `hasNonUnitStrides`）
fn unit_slice(r: &vector::ExtractStridedSliceOp) -> Option<(Vec<i64>, Vec<i64>)> {
    r.strides.int_values()?.iter().all(|&s| s == 1).then_some(())?;
    Some((r.offsets.int_values()?, r.sizes.int_values()?))
}

/// 用结果替换 `op`
fn replace_with<'a, T: mlircontext::Op<'a>>(rw: &mut Rewriter<'_, 'a>, op: OpId, t: &T) {
    let n = rw.create(t, op);
    let v = rw.ssa().result(n, 0);
    rw.replace(op, &[v]);
}

/// 从 `source` 按（偏移，大小，步长）取切片的 op；结果类型：前面的维取 `sizes`，其余同源（MLIR `ExtractStridedSliceOp::build`）
fn strided_slice(rw: &Rewriter<'_, '_>, source: ValueId, offsets: &[i64], sizes: &[i64], strides: &[i64]) -> Option<vector::ExtractStridedSliceOp> {
    let src = rw.ssa().value_type(source);
    let shape = src.shape()?;
    let dims: Vec<i64> = shape.iter().enumerate().map(|(i, d)| sizes.get(i).copied().unwrap_or(match d {
        Dim::Static(n) | Dim::Scalable(n) => *n,
        Dim::Dynamic => Dim::DYNAMIC,
    })).collect();
    let scalable: Vec<bool> = shape.iter().map(|d| matches!(d, Dim::Scalable(_))).collect();
    Some(vector::ExtractStridedSliceOp {
        source,
        offsets: Attribute::int_array(offsets),
        sizes: Attribute::int_array(sizes),
        strides: Attribute::int_array(strides),
        result: Type::vector(&dims, &scalable, src.element_type().clone().into_static()),
        ..Default::default()
    })
}

/// `extract_strided_slice(extract_strided_slice(x))` → 一个 `extract_strided_slice(x)`（偏移相加）。MLIR `StridedSliceFolder`
struct StridedSliceFolder;

impl<'a> Rule<'a> for StridedSliceFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(first) = rw.def::<vector::ExtractStridedSliceOp>(r.source) else { return false };
        let (Some((o2, s2)), Some((o1, s1))) = (unit_slice(r), unit_slice(&first)) else { return false };
        let Some(src_shape) = rw.ssa().value_type(first.source).dims() else { return false };
        let rank = o1.len().max(o2.len());
        let offsets: Vec<i64> = (0..rank).map(|i| o1.get(i).unwrap_or(&0) + o2.get(i).unwrap_or(&0)).collect();
        let sizes: Vec<i64> = (0..rank).map(|i| *s2.get(i).or(s1.get(i)).unwrap_or(&src_shape[i])).collect();
        let n = vector::ExtractStridedSliceOp {
            source: first.source,
            offsets: Attribute::int_array(&offsets),
            sizes: Attribute::int_array(&sizes),
            strides: Attribute::int_array(&alloc::vec![1; rank]),
            result: r.result.clone(),
            ..Default::default()
        };
        replace_with(rw, op, &n);
        true
    }
}

/// `extract_strided_slice(create_mask(ub..))` → `create_mask(ub - 偏移 ..)`（create_mask 自带截断，不必夹）。MLIR `StridedSliceCreateMaskFolder`
struct StridedSliceCreateMaskFolder;

impl<'a> Rule<'a> for StridedSliceCreateMaskFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mask) = rw.def::<vector::CreateMaskOp>(r.source) else { return false };
        let Some((offsets, _)) = unit_slice(r) else { return false };
        let mut dims = mask.mask_dim_sizes.clone();
        for (d, &off) in dims.iter_mut().zip(&offsets) {
            let ty = rw.ssa().value_type(*d).clone().into_static();
            let c = rw.create(&arith::Constant { value: Attribute::of_int(off.into(), ty.clone()), result: ty.clone(), ..Default::default() }, op);
            let c = rw.ssa().result(c, 0);
            let s = rw.create(&arith::SubI { lhs: *d, rhs: c, result: ty, ..Default::default() }, op);
            *d = rw.ssa().result(s, 0);
        }
        replace_with(rw, op, &vector::CreateMaskOp { mask_dim_sizes: dims, result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `extract_strided_slice(constant_mask)` → `constant_mask`（切出的界；有一维为 0 则全为 0）。MLIR `StridedSliceConstantMaskFolder`
struct StridedSliceConstantMaskFolder;

impl<'a> Rule<'a> for StridedSliceConstantMaskFolder {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mask) = rw.def::<vector::ConstantMaskOp>(r.source) else { return false };
        let (Some((offsets, sizes)), Some(bounds)) = (unit_slice(r), mask.mask_dim_sizes.dense_values()) else { return false };
        let mut dims: Vec<i64> = bounds.iter().zip(offsets.iter().zip(&sizes)).map(|(&b, (&o, &s))| ((o + s).min(b) - o).max(0)).collect();
        dims.extend_from_slice(&bounds[dims.len()..]);
        if dims.contains(&0) {
            dims.iter_mut().for_each(|d| *d = 0);
        }
        replace_with(rw, op, &vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&dims), result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `extract_strided_slice(broadcast(x))` → `broadcast(x)` 或 `broadcast(extract_strided_slice(x))`（源的维被切小才要切）。MLIR `StridedSliceBroadcast`
struct StridedSliceBroadcast;

impl<'a> Rule<'a> for StridedSliceBroadcast {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.def::<vector::BroadcastOp>(r.source) else { return false };
        let src_dims = rw.ssa().value_type(b.source).dims().unwrap_or_default();
        let Some(dst_dims) = r.result.dims() else { return false };
        let diff = dst_dims.len() - src_dims.len();
        let needs_slice = src_dims.iter().enumerate().any(|(i, &d)| d != 1 && d != dst_dims[i + diff]);
        let mut source = b.source;
        if needs_slice {
            let (Some(offsets), Some(sizes), Some(strides)) = (r.offsets.int_values(), r.sizes.int_values(), r.strides.int_values()) else { return false };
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
            source = rw.ssa().result(s, 0);
        }
        replace_with(rw, op, &vector::BroadcastOp { source, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// `extract_strided_slice(broadcast(标量 v))` → `broadcast(v)`。MLIR `StridedSliceSplat`
struct StridedSliceSplat;

impl<'a> Rule<'a> for StridedSliceSplat {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.def::<vector::BroadcastOp>(r.source) else { return false };
        if rw.ssa().value_type(b.source).shaped().is_some() {
            return false;
        }
        replace_with(rw, op, &vector::BroadcastOp { source: b.source, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// 连续的 N 维切片（外层各维大小 1、内层整维）→ `shape_cast(extract)`。MLIR `ContiguousExtractStridedSliceToExtract`
struct ContiguousExtractStridedSliceToExtract;

impl<'a> Rule<'a> for ContiguousExtractStridedSliceToExtract {
    type Root = vector::ExtractStridedSliceOp;

    fn rewrite(&self, r: &vector::ExtractStridedSliceOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((offsets, sizes)) = unit_slice(r) else { return false };
        let src_ty = rw.ssa().value_type(r.source).clone().into_static();
        let Some(shape) = src_ty.dims() else { return false };
        if is_scalable(&src_ty) || shape.is_empty() {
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
            static_position: Attribute::dense_i64(&offsets[..n]),
            result: Type::vector(&shape[n..], &alloc::vec![false; shape.len() - n], src_ty.element_type().clone()),
            ..Default::default()
        };
        let e = rw.create(&e, op);
        let e = rw.ssa().result(e, 0);
        replace_with(rw, op, &vector::ShapeCastOp { source: e, result: r.result.clone(), ..Default::default() });
        true
    }
}

/// 有可伸缩维
fn is_scalable(ty: &Type<'_>) -> bool {
    ty.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Scalable(_))))
}

/// `v` 由标量的 `broadcast` 定义时那个标量（MLIR `getScalarSplatSource`）
fn scalar_splat_source(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    let b = rw.def::<vector::BroadcastOp>(v)?;
    rw.ssa().value_type(b.source).shaped().is_none().then_some(b.source)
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
        let Some(e) = rw.def::<vector::ExtractStridedSliceOp>(r.value_to_store) else { return false };
        if e.source != r.dest || e.strides.int_values() != r.strides.int_values() || e.offsets.int_values() != r.offsets.int_values() {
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
        let dest_ty = rw.ssa().value_type(r.dest).clone().into_static();
        let Some(dst_shape) = dest_ty.dims() else { return false };
        if is_scalable(&dest_ty) {
            return false;
        }
        let total: i64 = dst_shape.iter().product();
        if total > 256 && rw.ssa().uses(r.dest).len() != 1 {
            return false;
        }
        let (Some(da), Some(sa)) = (rw.constant(r.dest), rw.constant(r.value_to_store)) else { return false };
        if da.is_poison() || sa.is_poison() {
            return false;
        }
        let (Ok(dk), Ok(sk)) = (Const::try_from(&da), Const::try_from(&sa)) else { return false };
        let (Some(offsets), Some(strides)) = (r.offsets.int_values(), r.strides.int_values()) else { return false };
        if !dk.elements || !sk.elements || strides.iter().any(|&s| s != 1) {
            return false;
        }
        let Some(slice) = rw.ssa().value_type(r.value_to_store).dims() else { return false };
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
        replace_with(rw, op, &arith::Constant { value: Attribute::from(k).into_static(), result: dest_ty, ..Default::default() });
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
        replace_with(rw, op, &vector::BroadcastOp { source: s, vector: r.vector.clone(), ..Default::default() });
        true
    }
}

/// 交错取两个同类型 1 维向量的 `shuffle`（mask 为 `0, n, 1, n+1, ..`）→ `interleave`。MLIR `ShuffleInterleave`
struct ShuffleInterleave;

impl<'a> Rule<'a> for ShuffleInterleave {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(res) = r.vector.dims() else { return false };
        if is_scalable(&r.vector) || res.len() != 1 {
            return false;
        }
        let (t1, t2) = (rw.ssa().value_type(r.v1), rw.ssa().value_type(r.v2));
        let Some(n1) = t1.element_count() else { return false };
        if t1 != t2 || (n1 * 2) as i64 != res[0] {
            return false;
        }
        let Some(mask) = r.mask.dense_values() else { return false };
        let half = res[0] / 2;
        if (0..half).any(|i| mask[2 * i as usize] != i || mask[2 * i as usize + 1] != half + i) {
            return false;
        }
        replace_with(rw, op, &vector::InterleaveOp { lhs: r.v1, rhs: r.v2, result: r.vector.clone(), ..Default::default() });
        true
    }
}

/// 0 维输入、mask 只有一项的 `shuffle` → `broadcast`（mask 为 0 取 `v1`，否则 `v2`）。MLIR `Canonicalize0DShuffleOp`
struct Canonicalize0DShuffleOp;

impl<'a> Rule<'a> for Canonicalize0DShuffleOp {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.ssa().value_type(r.v1).dims().is_none_or(|d| !d.is_empty()) {
            return false;
        }
        let Some(mask) = r.mask.dense_values() else { return false };
        if mask.len() != 1 {
            return false;
        }
        let source = if mask[0] == 0 { r.v1 } else { r.v2 };
        replace_with(rw, op, &vector::BroadcastOp { source, vector: r.vector.clone(), ..Default::default() });
        true
    }
}

/// mask 全是 poison → `ub.poison`；没被 mask 用到的操作数换成 `ub.poison`。MLIR `FoldUnusedShuffleOperand`
struct FoldUnusedShuffleOperand;

impl<'a> Rule<'a> for FoldUnusedShuffleOperand {
    type Root = vector::Shuffle;

    fn rewrite(&self, r: &vector::Shuffle, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mask) = r.mask.dense_values() else { return false };
        if mask.iter().all(|&m| m == -1) {
            replace_with(rw, op, &ub::PoisonOp { result: r.vector.clone(), ..Default::default() });
            return true;
        }
        let n1 = rw.ssa().value_type(r.v1).dims().map_or(1, |d| d.first().copied().unwrap_or(1));
        let unused1 = !mask.iter().any(|&m| m != -1 && m < n1);
        let unused2 = !mask.iter().any(|&m| m != -1 && m >= n1);
        for (unused, v, i) in [(unused1, r.v1, 0), (unused2, r.v2, 1)] {
            if !unused || rw.constant(v).is_some_and(|a| a.is_poison()) {
                continue;
            }
            let ty = rw.ssa().value_type(v).clone().into_static();
            let p = rw.create(&ub::PoisonOp { result: ty, ..Default::default() }, op);
            let p = rw.ssa().result(p, 0);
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
        let Some(inner) = rw.def::<vector::BroadcastOp>(r.source) else { return false };
        replace_with(rw, op, &vector::BroadcastOp { source: inner.source, vector: r.vector.clone(), ..Default::default() });
        true
    }
}

/// 元素个数不变的向量 `broadcast` → `shape_cast`。MLIR `BroadcastToShapeCast`
struct BroadcastToShapeCast;

impl<'a> Rule<'a> for BroadcastToShapeCast {
    type Root = vector::BroadcastOp;

    fn rewrite(&self, r: &vector::BroadcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ssa().value_type(r.source);
        if src.shaped().is_none() || src.element_count().is_none() || src.element_count() != r.vector.element_count() {
            return false;
        }
        replace_with(rw, op, &vector::ShapeCastOp { source: r.source, result: r.vector.clone(), ..Default::default() });
        true
    }
}

/// `v` 由类似 broadcast 的 op 定义时它的输入：`broadcast`，或只在前面补 1 的 `shape_cast`（MLIR `isBroadcastLike`）
fn broadcast_like_input(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ValueId> {
    if let Some(b) = rw.def::<vector::BroadcastOp>(v) {
        return Some(b.source);
    }
    let sc = rw.def::<vector::ShapeCastOp>(v)?;
    let (src, dst) = (rw.ssa().value_type(sc.source).dims()?, sc.result.dims()?);
    (src.len() <= dst.len() && dst[dst.len() - src.len()..] == src[..]).then_some(sc.source)
}

/// `src` 能 `broadcast` 成向量类型 `dst`（MLIR `isBroadcastableTo`）
fn broadcastable(src: &Type<'_>, dst: &Type<'_>) -> bool {
    let Some(d) = dst.shape() else { return false };
    let Some(s) = src.shape() else { return src == dst.element_type() };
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
fn bool_constant<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, ty: &Type<'static>, b: bool) {
    let k = Const { ty: ty.clone(), values: alloc::vec![Scalar::Int(ApInt::new(1, i128::from(b)))], elements: ty.shaped().is_some() };
    replace_with(rw, op, &arith::Constant { value: Attribute::from(k).into_static(), result: ty.clone(), ..Default::default() });
}

/// `extract(broadcast(x))`（结果是向量、`x` 能直接 broadcast 到结果）→ `broadcast(x)`。MLIR `ExtractOpFromBroadcast`
struct ExtractOpFromBroadcast;

impl<'a> Rule<'a> for ExtractOpFromBroadcast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(src) = broadcast_like_input(rw, r.source) else { return false };
        if r.result.shaped().is_none() || !broadcastable(rw.ssa().value_type(src), &r.result) {
            return false;
        }
        replace_with(rw, op, &vector::BroadcastOp { source: src, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// 值 `v` 由 `arith.constant` 定义的整数
fn arith_int(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<i64> {
    let c = rw.def::<arith::Constant>(v)?;
    i64::try_from(c.value.int().ok()?).ok()
}

/// `extract(create_mask)` → 全假常量（某个取的位置在界外，或 mask 本身全假）或剩下维的 `create_mask`。MLIR `ExtractOpFromCreateMask`
struct ExtractOpFromCreateMask;

impl<'a> Rule<'a> for ExtractOpFromCreateMask {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mask) = rw.def::<vector::CreateMaskOp>(r.source) else { return false };
        let (Some(pos), Some(shape)) = (r.static_position.dense_values(), mask.result.dims()) else { return false };
        if r.result.shaped().is_none() {
            return false;
        }
        let mut all_false = mask.mask_dim_sizes.iter().any(|&v| arith_int(rw, v).is_some_and(|n| n <= 0));
        let mut unknown = false;
        for (i, &p) in pos.iter().enumerate() {
            if all_false {
                break;
            }
            let Some(bound) = arith_int(rw, mask.mask_dim_sizes[i]) else {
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
            bool_constant(rw, op, &r.result, false);
        } else if !unknown {
            let dims = mask.mask_dim_sizes[pos.len()..].to_vec();
            replace_with(rw, op, &vector::CreateMaskOp { mask_dim_sizes: dims, result: r.result.clone(), ..Default::default() });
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
        let Some(mask) = rw.def::<vector::ConstantMaskOp>(r.source) else { return false };
        let (Some(pos), Some(bounds), Some(shape)) = (r.static_position.dense_values(), mask.mask_dim_sizes.dense_values(), mask.result.dims()) else { return false };
        for (i, &p) in pos.iter().enumerate() {
            if p == i64::MIN {
                if bounds[i] == shape[i] {
                    continue;
                }
                return false;
            }
            if p >= bounds[i] {
                bool_constant(rw, op, &r.result, false);
                return true;
            }
        }
        if r.result.shaped().is_some() {
            replace_with(rw, op, &vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&bounds[pos.len()..]), result: r.result.clone(), ..Default::default() });
        } else {
            bool_constant(rw, op, &r.result, true);
        }
        true
    }
}

/// 元素个数不变、位置全为 0 的 `extract` → `shape_cast`。MLIR `ExtractToShapeCast`
struct ExtractToShapeCast;

impl<'a> Rule<'a> for ExtractToShapeCast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.result.shaped().is_none() || rw.ssa().value_type(r.source).element_count() != r.result.element_count() {
            return false;
        }
        if !r.dynamic_position.is_empty() || !r.static_position.dense_values().is_some_and(|p| p.iter().all(|&x| x == 0)) {
            return false;
        }
        replace_with(rw, op, &vector::ShapeCastOp { source: r.source, result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `extract(insert(s, v, p), q)`：`q` 是 `p` 的真前缀、余下各维都是 1 → `shape_cast(s)` 或 `broadcast(s)`。MLIR `FoldExtractFromInsertUnitDim`
struct FoldExtractFromInsertUnitDim;

impl<'a> Rule<'a> for FoldExtractFromInsertUnitDim {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ins) = rw.def::<vector::InsertOp>(r.source) else { return false };
        if !r.dynamic_position.is_empty() || !ins.dynamic_position.is_empty() {
            return false;
        }
        let (Some(ep), Some(ip), Some(shape)) = (r.static_position.dense_values(), ins.static_position.dense_values(), rw.ssa().value_type(r.source).dims()) else { return false };
        if ep.len() >= ip.len() || ep[..] != ip[..ep.len()] || shape[ep.len()..].iter().any(|&d| d != 1) {
            return false;
        }
        if rw.ssa().value_type(ins.value_to_store).shaped().is_some() {
            replace_with(rw, op, &vector::ShapeCastOp { source: ins.value_to_store, result: r.result.clone(), ..Default::default() });
        } else {
            replace_with(rw, op, &vector::BroadcastOp { source: ins.value_to_store, vector: r.result.clone(), ..Default::default() });
        }
        true
    }
}

/// `extract(shape_cast(x))` 元素个数同 `x` → `shape_cast(x)`。MLIR `foldExtractFromShapeCastToShapeCast`
struct ExtractFromShapeCastToShapeCast;

impl<'a> Rule<'a> for ExtractFromShapeCastToShapeCast {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(sc) = rw.def::<vector::ShapeCastOp>(r.source) else { return false };
        if r.result.shaped().is_none() || rw.ssa().value_type(sc.source).element_count() != r.result.element_count() {
            return false;
        }
        replace_with(rw, op, &vector::ShapeCastOp { source: sc.source, result: r.result.clone(), ..Default::default() });
        true
    }
}

/// 从 `from_elements` 取子向量 → 更小的 `from_elements`。MLIR `foldExtractFromFromElements`
struct ExtractFromFromElements;

impl<'a> Rule<'a> for ExtractFromFromElements {
    type Root = vector::ExtractOp;

    fn rewrite(&self, r: &vector::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(fe) = rw.def::<vector::FromElementsOp>(r.source) else { return false };
        let (Some(res), Some(input)) = (r.result.dims(), fe.dest.dims()) else { return false };
        if !r.dynamic_position.is_empty() || r.result.shaped().is_none() || is_scalable(&r.result) || is_scalable(&fe.dest) {
            return false;
        }
        let Some(mut first) = r.static_position.dense_values() else { return false };
        first.resize(first.len() + res.len(), 0);
        let (mut flat, mut stride) = (0i64, 1i64);
        for i in (0..input.len()).rev() {
            flat += first[i] * stride;
            stride *= input[i];
        }
        let n: i64 = res.iter().product();
        let Some(elements) = fe.elements.get(flat as usize..(flat + n) as usize) else { return false };
        replace_with(rw, op, &vector::FromElementsOp { elements: elements.to_vec(), dest: r.result.clone(), ..Default::default() });
        true
    }
}

/// 置换不改变非单位维（不可伸缩的 1 不算）的先后（MLIR `isOrderPreserving`）
fn order_preserving(perm: &[i64], src: &Type<'_>) -> bool {
    let Some(shape) = src.shape() else { return false };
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
        let Some(perm) = r.permutation.dense_values() else { return false };
        let permute = |v: &[ValueId]| perm.iter().map(|&p| v[p as usize]).collect::<Vec<_>>();
        if let Some(m) = rw.def::<vector::CreateMaskOp>(r.vector) {
            replace_with(rw, op, &vector::CreateMaskOp { mask_dim_sizes: permute(&m.mask_dim_sizes), result: r.result.clone(), ..Default::default() });
            return true;
        }
        let Some(m) = rw.def::<vector::ConstantMaskOp>(r.vector) else { return false };
        let Some(b) = m.mask_dim_sizes.dense_values() else { return false };
        let nb: Vec<i64> = perm.iter().map(|&p| b[p as usize]).collect();
        replace_with(rw, op, &vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&nb), result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `transpose(shape_cast(x))`（保序置换）→ `shape_cast(x)`。MLIR `FoldTransposeShapeCast`
struct FoldTransposeShapeCast;

impl<'a> Rule<'a> for FoldTransposeShapeCast {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(sc) = rw.def::<vector::ShapeCastOp>(r.vector) else { return false };
        if !r.permutation.dense_values().is_some_and(|p| order_preserving(&p, rw.ssa().value_type(r.vector))) {
            return false;
        }
        replace_with(rw, op, &vector::ShapeCastOp { source: sc.source, result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `transpose(transpose(x))` → 一个 `transpose(x)`（置换合成）。MLIR `TransposeFolder`
struct TransposeFolder;

impl<'a> Rule<'a> for TransposeFolder {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(parent) = rw.def::<vector::TransposeOp>(r.vector) else { return false };
        let (Some(p1), Some(p2)) = (parent.permutation.dense_values(), r.permutation.dense_values()) else { return false };
        let perm: Vec<i64> = p2.iter().map(|&i| p1[i as usize]).collect();
        replace_with(rw, op, &vector::TransposeOp { vector: parent.vector, permutation: Attribute::dense_i64(&perm), result: r.result.clone(), ..Default::default() });
        true
    }
}

/// `transpose(splat(v))` → `broadcast(v)`。MLIR `FoldTransposeSplat`
struct FoldTransposeSplat;

impl<'a> Rule<'a> for FoldTransposeSplat {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(s) = scalar_splat_source(rw, r.vector) else { return false };
        replace_with(rw, op, &vector::BroadcastOp { source: s, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// `transpose(from_elements)` → 元素重排后的 `from_elements`。MLIR `FoldTransposeFromElements`
struct FoldTransposeFromElements;

impl<'a> Rule<'a> for FoldTransposeFromElements {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(fe) = rw.def::<vector::FromElementsOp>(r.vector) else { return false };
        let (Some(perm), Some(src), Some(dst)) = (r.permutation.dense_values(), fe.dest.dims(), r.result.dims()) else { return false };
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
        replace_with(rw, op, &vector::FromElementsOp { elements, dest: r.result.clone(), ..Default::default() });
        true
    }
}

/// `transpose(broadcast(x))`：置换只在 broadcast 的各组内部 → `broadcast(x)`。MLIR `FoldTransposeBroadcast`
struct FoldTransposeBroadcast;

impl<'a> Rule<'a> for FoldTransposeBroadcast {
    type Root = vector::TransposeOp;

    fn rewrite(&self, r: &vector::TransposeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.def::<vector::BroadcastOp>(r.vector) else { return false };
        if let Some(input) = rw.ssa().value_type(b.source).dims() {
            let (Some(perm), Some(out)) = (r.permutation.dense_values(), r.result.dims()) else { return false };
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
        replace_with(rw, op, &vector::BroadcastOp { source: b.source, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// `shape_cast(create_mask / constant_mask)` 只去掉末尾值为 1 的单位维 → 更低维的 mask。MLIR `ShapeCastCreateMaskFolderTrailingOneDim`
struct ShapeCastCreateMaskFolderTrailingOneDim;

impl<'a> Rule<'a> for ShapeCastCreateMaskFolderTrailingOneDim {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src_ty = rw.ssa().value_type(r.source).clone().into_static();
        let (Some(src), Some(res)) = (src_ty.shape(), r.result.shape()) else { return false };
        let mut keep = src.len();
        while keep > 0 && src[keep - 1] == Dim::Static(1) {
            keep -= 1;
        }
        let keep = keep.max(1).min(src.len());
        if src[..keep] != res[..] || src.len() == res.len() {
            return false;
        }
        if let Some(m) = rw.def::<vector::CreateMaskOp>(r.source) {
            if m.mask_dim_sizes[keep..].iter().any(|&v| arith_int(rw, v) != Some(1)) {
                return false;
            }
            replace_with(rw, op, &vector::CreateMaskOp { mask_dim_sizes: m.mask_dim_sizes[..keep].to_vec(), result: r.result.clone(), ..Default::default() });
            return true;
        }
        let Some(m) = rw.def::<vector::ConstantMaskOp>(r.source) else { return false };
        let Some(b) = m.mask_dim_sizes.dense_values() else { return false };
        if b[keep..].iter().any(|&x| x != 1) {
            return false;
        }
        replace_with(rw, op, &vector::ConstantMaskOp { mask_dim_sizes: Attribute::dense_i64(&b[..keep]), result: r.result.clone(), ..Default::default() });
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
        let Some(b) = rw.def::<vector::BroadcastOp>(r.source) else { return false };
        let src_ty = rw.ssa().value_type(b.source);
        if let Some(src) = src_ty.dims() {
            let (Some(dst), Some(bc)) = (r.result.dims(), b.vector.dims()) else { return false };
            if !broadcastable(src_ty, &r.result) {
                return false;
            }
            if src.iter().product::<i64>() != 1 && stretching(&src, &dst) != stretching(&src, &bc) {
                return false;
            }
        }
        replace_with(rw, op, &vector::BroadcastOp { source: b.source, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// `shape_cast(from_elements)` → 结果类型的 `from_elements`。MLIR `FoldShapeCastOfFromElements`
struct FoldShapeCastOfFromElements;

impl<'a> Rule<'a> for FoldShapeCastOfFromElements {
    type Root = vector::ShapeCastOp;

    fn rewrite(&self, r: &vector::ShapeCastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(fe) = rw.def::<vector::FromElementsOp>(r.source) else { return false };
        replace_with(rw, op, &vector::FromElementsOp { elements: fe.elements, dest: r.result.clone(), ..Default::default() });
        true
    }
}

/// 插入的向量与目标元素个数相同 → `broadcast`。MLIR `InsertToBroadcast`
struct InsertToBroadcast;

impl<'a> Rule<'a> for InsertToBroadcast {
    type Root = vector::InsertOp;

    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let src = rw.ssa().value_type(r.value_to_store);
        if src.shaped().is_none() || src.element_count() != r.result.element_count() {
            return false;
        }
        replace_with(rw, op, &vector::BroadcastOp { source: r.value_to_store, vector: r.result.clone(), ..Default::default() });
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
        replace_with(rw, op, &vector::BroadcastOp { source: s, vector: r.result.clone(), ..Default::default() });
        true
    }
}

/// 一串静态位置的 `insert` 把目标的每个元素都写满了 → `from_elements`（向量插入值经 `to_elements` 拆开）。
/// 链尾（结果不再被插入）才做；链中间的 insert 只能有一处用。MLIR `InsertChainFullyInitialized`
struct InsertChainFullyInitialized;

impl<'a> Rule<'a> for InsertChainFullyInitialized {
    type Root = vector::InsertOp;

    fn rewrite(&self, r: &vector::InsertOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(shape) = r.result.dims() else { return false };
        if is_scalable(&r.result) {
            return false;
        }
        let res = rw.ssa().result(op, 0);
        if rw.ssa().uses(res).iter().any(|u| rw.ssa().get::<vector::InsertOp>(u.op).is_some_and(|i| i.dest == res)) {
            return false;
        }
        let mut chain = alloc::vec![r.clone()];
        loop {
            let cur = chain.last().unwrap();
            if !cur.dynamic_position.is_empty() {
                return false;
            }
            let Some(next) = rw.def::<vector::InsertOp>(cur.dest) else { break };
            if rw.ssa().uses(cur.dest).len() != 1 {
                return false;
            }
            chain.push(next);
        }
        let n: i64 = shape.iter().product();
        let mut init = alloc::vec![false; n as usize];
        let mut count = 0;
        let mut pending = Vec::new();
        for ins in &chain {
            let Some(pos) = ins.static_position.dense_values() else { return false };
            if pos.contains(&-1) {
                return false;
            }
            let begin = (0..shape.len()).fold(0i64, |acc, d| acc * shape[d] + pos.get(d).copied().unwrap_or(0));
            let size = rw.ssa().value_type(ins.value_to_store).element_count().map_or(1, |c| c as i64);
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
            let ty = rw.ssa().value_type(v).clone().into_static();
            if ty.shaped().is_none() {
                elements[begin as usize] = v;
                continue;
            }
            let te = rw.create(&vector::ToElementsOp { source: v, elements: alloc::vec![ty.element_type().clone(); size as usize], ..Default::default() }, op);
            for k in 0..size as usize {
                elements[begin as usize + k] = rw.ssa().result(te, k);
            }
        }
        replace_with(rw, op, &vector::FromElementsOp { elements, dest: r.result.clone(), ..Default::default() });
        true
    }
}
