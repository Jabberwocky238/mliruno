//! 切片的偏移、大小、步长（上游 `OffsetSizeAndStrideOpInterface`、`verifyInBoundsSlice`、`computeRankReductionMask`）。

use alloc::{format, string::String, vec::Vec};

use mlircontext::{Attr, Interners, Ty};

use crate::shaped::Shaped;
use crate::{Const, Constraint};

/// `static_*` 稠密数组属性的值（不是时为空）
fn statics(itn: &Interners, a: Attr) -> Vec<i64> {
    Const::ints_of(itn, a).unwrap_or_default()
}

/// 上游 `verifyOffsetSizeAndStrideOp`：`max` 是 offsets / sizes / strides 各自的个数（`getArrayAttrMaxRanks`）
fn offset_size_stride(itn: &Interners, max: [usize; 3], dynamic: [&[Ty]; 3], statics: [&Attr; 3]) -> Result<(), String> {
    let [so, ss, st] = statics.map(|a| self::statics(itn, *a));
    let [o, s, t] = dynamic;
    let count = |v: &[i64]| v.iter().filter(|n| **n == Shaped::DYNAMIC).count();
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
    if let Some(n) = so.iter().find(|n| **n < 0 && **n != Shaped::DYNAMIC) {
        return Err(format!("expected offsets to be non-negative, but got {n}"));
    }
    if let Some(n) = ss.iter().find(|n| **n < 0 && **n != Shaped::DYNAMIC) {
        return Err(format!("expected sizes to be non-negative, but got {n}"));
    }
    Ok(())
}

/// 字段引用的元组：带秩的值或类型，再是 offsets / sizes / strides 的动态值与静态属性
type Oss<'f, R> = (R, &'f [Ty], &'f [Ty], &'f [Ty], &'f Attr, &'f Attr, &'f Attr);

/// `OffsetSizeStride(源, offsets, sizes, strides, static_offsets, static_sizes, static_strides)`：`OffsetSizeAndStrideOpInterface`，
/// 三者的个数都是“源”（操作数或结果）的秩
pub struct OffsetSizeStride;

impl Constraint<Oss<'_, Ty>> for OffsetSizeStride {
    fn check(itn: &Interners, (src, o, s, t, so, ss, st): Oss<'_, Ty>) -> Result<(), String> {
        let r = Shaped::of(src, itn).and_then(|s| s.rank()).unwrap_or(0);
        offset_size_stride(itn, [r; 3], [o, s, t], [so, ss, st])
    }
}

/// `memref.reinterpret_cast` 的 `OffsetSizeAndStrideOpInterface`：一个偏移，大小与步长各结果的秩个
pub struct SingleOffsetSizeStride;

impl Constraint<Oss<'_, Ty>> for SingleOffsetSizeStride {
    fn check(itn: &Interners, (ty, o, s, t, so, ss, st): Oss<'_, Ty>) -> Result<(), String> {
        let r = Shaped::of(ty, itn).and_then(|s| s.rank()).unwrap_or(0);
        offset_size_stride(itn, [1, r, r], [o, s, t], [so, ss, st])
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
        if n == Shaped::DYNAMIC || o == Shaped::DYNAMIC {
            continue;
        }
        if o >= n {
            return Err(format!("offset {i} is out-of-bounds: {o} >= {n}"));
        }
        if s == Shaped::DYNAMIC || t == Shaped::DYNAMIC || s == 0 {
            continue;
        }
        let last = o + (s - 1) * t;
        if last >= n {
            return Err(format!("slice along dimension {i} runs out-of-bounds: {last} >= {n}"));
        }
    }
    Ok(())
}
