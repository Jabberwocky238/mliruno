//! 多个方言共用的有形状类型的结构约束（上游 `Dialect/Utils/VerificationUtils.cpp`、memref 的 `IndexedAccessOpInterface`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, OpId, ShapedType as _, Type, ValueId};

use crate::{Constraint, SsaCfg};

/// 有秩类型的动态维个数
fn dynamic_dims(ty: &Type<'_>) -> Option<usize> {
    Some(ty.shaped()?.shape.as_ref()?.iter().filter(|d| matches!(d, Dim::Dynamic)).count())
}

/// `DynamicSizes(sizes, result)`：动态大小操作数的个数等于结果类型的动态维数（`verifyDynamicDimensionCount`）
pub struct DynamicSizes;

impl Constraint<(&Vec<ValueId>, &Type<'static>)> for DynamicSizes {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (sizes, ty): (&Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        match dynamic_dims(ty) {
            Some(n) if n != sizes.len() => Err(format!("incorrect number of dynamic sizes, has {}, expected {n}", sizes.len())),
            _ => Ok(()),
        }
    }
}

/// `IndexedAccess(memref, indices)`：下标个数等于 memref 的秩（memref 的 `IndexedAccessOpInterface`）
pub struct IndexedAccess;

impl Constraint<(&ValueId, &Vec<ValueId>)> for IndexedAccess {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (memref, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        let Ok(m) = mlircontext::MemRefType::try_from(ssa.value(*memref).ty()) else { return Ok(()) };
        match m.rank() {
            Some(r) if r != indices.len() => Err(format!("invalid number of indices for accessed memref, expected {r} but got {}", indices.len())),
            _ => Ok(()),
        }
    }
}

/// `static_*` 稠密数组属性的值（不是时为空）
fn statics(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

/// 上游 `verifyOffsetSizeAndStrideOp`：`max` 是 offsets / sizes / strides 各自的个数（`getArrayAttrMaxRanks`）
fn offset_size_stride(max: [usize; 3], dynamic: [&[ValueId]; 3], statics: [&Attribute<'_>; 3]) -> Result<(), String> {
    let [so, ss, st] = statics.map(self::statics);
    let [o, s, t] = dynamic;
    let count = |v: &[i64]| v.iter().filter(|n| **n == Dim::DYNAMIC).count();
    for (name, vals, st_vals) in [("sizes", s, &ss), ("strides", t, &st), ("offsets", o, &so)] {
        if vals.len() != count(st_vals) {
            return Err(format!("expected the number of '{name}' to match the number of dynamic entries in 'static_{name}' ({} vs {})", vals.len(), count(st_vals)));
        }
    }
    if !(so.len() == 1 && max[0] == 1) && so.len() != ss.len() {
        return Err(format!("expected mixed offsets rank to match mixed sizes rank ({} vs {}) so the rank of the result type is well-formed.", so.len(), ss.len()));
    }
    if ss.len() != st.len() {
        return Err(format!("expected mixed sizes rank to match mixed strides rank ({} vs {}) so the rank of the result type is well-formed.", ss.len(), st.len()));
    }
    for ((name, n), (vals, st_vals)) in [("offset", max[0]), ("size", max[1]), ("stride", max[2])].into_iter().zip([(o, &so), (s, &ss), (t, &st)]) {
        if st_vals.len() != n {
            return Err(format!("expected {n} {name} values, got {}", st_vals.len()));
        }
        if vals.len() != count(st_vals) {
            return Err(format!("expected {} dynamic {name} values", count(st_vals)));
        }
    }
    if let Some(n) = so.iter().find(|n| **n < 0 && **n != Dim::DYNAMIC) {
        return Err(format!("expected offsets to be non-negative, but got {n}"));
    }
    if let Some(n) = ss.iter().find(|n| **n < 0 && **n != Dim::DYNAMIC) {
        return Err(format!("expected sizes to be non-negative, but got {n}"));
    }
    Ok(())
}

/// 字段引用的元组：带秩的值或类型，再是 offsets / sizes / strides 的动态值与静态属性
type Oss<'f, R> = (R, &'f Vec<ValueId>, &'f Vec<ValueId>, &'f Vec<ValueId>, &'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>);

/// `OffsetSizeStride(源, offsets, sizes, strides, static_offsets, static_sizes, static_strides)`：`OffsetSizeAndStrideOpInterface`，
/// 三者的个数都是“源”的秩（源是值时取其类型，是结果字段时取字段）
pub struct OffsetSizeStride;

impl Constraint<Oss<'_, &ValueId>> for OffsetSizeStride {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, o, s, t, so, ss, st): Oss<'_, &ValueId>) -> Result<(), String> {
        let r = ssa.value(*src).ty().dims().map_or(0, |d| d.len());
        offset_size_stride([r; 3], [o, s, t], [so, ss, st])
    }
}

impl Constraint<Oss<'_, &Type<'static>>> for OffsetSizeStride {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty, o, s, t, so, ss, st): Oss<'_, &Type<'static>>) -> Result<(), String> {
        let r = ty.dims().map_or(0, |d| d.len());
        offset_size_stride([r; 3], [o, s, t], [so, ss, st])
    }
}

/// `memref.reinterpret_cast` 的 `OffsetSizeAndStrideOpInterface`：一个偏移，大小与步长各结果的秩个
pub struct SingleOffsetSizeStride;

impl Constraint<Oss<'_, &Type<'static>>> for SingleOffsetSizeStride {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (ty, o, s, t, so, ss, st): Oss<'_, &Type<'static>>) -> Result<(), String> {
        let r = ty.dims().map_or(0, |d| d.len());
        offset_size_stride([1, r, r], [o, s, t], [so, ss, st])
    }
}

/// 上游 `computeRankReductionMask`（不把动态当匹配）：`original` 去掉哪些 1 维得到 `reduced`
pub(crate) fn rank_reduction_mask(original: &[i64], reduced: &[i64]) -> Option<Vec<bool>> {
    let mut unused = alloc::vec![false; original.len()];
    let mut k = 0;
    for (i, &o) in original.iter().enumerate() {
        if k < reduced.len() && o == reduced[k] {
            k += 1;
            continue;
        }
        unused[i] = true;
        if o != 1 {
            return None;
        }
    }
    (k == reduced.len()).then_some(unused)
}

/// 上游 `verifyInBoundsSlice`：静态的偏移、大小、步长不越出 `shape`
pub(crate) fn in_bounds_slice(shape: &[i64], offsets: &[i64], sizes: &[i64], strides: &[i64]) -> Result<(), String> {
    for (i, (((&n, &o), &s), &t)) in shape.iter().zip(offsets).zip(sizes).zip(strides).enumerate() {
        if n == Dim::DYNAMIC || o == Dim::DYNAMIC {
            continue;
        }
        if o >= n {
            return Err(format!("offset {i} is out-of-bounds: {o} >= {n}"));
        }
        if s == Dim::DYNAMIC || t == Dim::DYNAMIC || s == 0 {
            continue;
        }
        let last = o + (s - 1) * t;
        if last >= n {
            return Err(format!("slice along dimension {i} runs out-of-bounds: {last} >= {n}"));
        }
    }
    Ok(())
}

/// `[[0, 1], [2]]` 形式的 reassociation 属性
pub(crate) fn reassociation(a: &Attribute<'_>) -> Vec<Vec<i64>> {
    let Attribute::Array(groups) = a else { return Vec::new() };
    groups
        .iter()
        .map(|g| match g {
            Attribute::Array(xs) => xs.iter().filter_map(|x| x.int().ok().and_then(|v| i64::try_from(v).ok())).collect(),
            _ => Vec::new(),
        })
        .collect()
}
