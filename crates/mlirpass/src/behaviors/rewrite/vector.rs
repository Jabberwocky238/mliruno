//! vector 方言的规范化规则（MLIR `VectorOps.cpp` 的各 `getCanonicalizationPatterns`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Const, Dim, IntoStatic, OpId, Type, ValueId};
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
        .add(BroadcastToShapeCast);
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
