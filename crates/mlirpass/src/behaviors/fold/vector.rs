//! vector 方言的折叠与常量物化（MLIR `VectorOps.cpp` 的各 `fold`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Const, OpId, ValueId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, ub, vector};

use super::arith::{attr, bool_scalar, def, filled, konst, poisoned, value};
use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<vector::BroadcastOp>().add::<vector::ConstantMaskOp>().add::<vector::InsertOp>();
    // `VectorDialect::materializeConstant`：poison 物化成 `ub.poison`，其余用 `arith.constant`
    t.materialize_with::<ub::PoisonOp>("vector");
    t.materialize_with::<arith::Constant>("vector");
}

/// `BroadcastOp::fold`：同类型时就是源；源是 poison 则结果是 poison；源是与结果元素同类型的标量常量、
/// 或 splat 常量时，结果是 splat 常量
impl<'a> Fold<'a> for vector::BroadcastOp {
    fn fold(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        if *ssa.value_type(self.source) == self.vector {
            return value(self.source);
        }
        if let Some(p) = poisoned(c, 1) {
            return Some(p);
        }
        let k = konst(c, 0)?;
        let v = if k.elements {
            if !k.is_splat() {
                return None;
            }
            k.values[0]
        } else {
            if k.ty != *self.vector.element_type() {
                return None;
            }
            *k.values.first()?
        };
        filled(v, &self.vector)
    }
}

/// 静态下标里的动态占位（MLIR 的 `ShapedType::kDynamic`）
const DYNAMIC: i64 = i64::MIN;
/// poison 下标（MLIR 的 `kPoisonIndex`）
const POISON_INDEX: i64 = -1;

/// `ConstantMaskOp::fold`：全满 → 全真 splat；全 0 → 全假 splat；0 维看唯一的界是否为 1
impl<'a> Fold<'a> for vector::ConstantMaskOp {
    fn fold(&self, _: &SsaCfg<'a>, _: OpId, _: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let bounds = self.mask_dim_sizes.dense_values()?;
        let shape = self.result.dims()?;
        if shape.is_empty() {
            return filled(bool_scalar(*bounds.first()? == 1), &self.result);
        }
        if bounds == shape {
            return filled(bool_scalar(true), &self.result);
        }
        if bounds.iter().all(|&b| b == 0) {
            return filled(bool_scalar(false), &self.result);
        }
        None
    }
}

/// 动态下标中是常量的那些并进静态下标后的（静态下标，剩下的动态下标）；常量要在 `[-1, 维长)` 内（-1 是 poison）。
/// `c` 是全部操作数的常量值，动态下标从第 `first` 个操作数开始（MLIR `extractInsertFoldConstantOp`）
fn fold_constant_indices(statics: &[i64], dynamics: &[ValueId], c: &[Option<&Attribute<'_>>], first: usize, shape: &[i64]) -> Option<(Vec<i64>, Vec<ValueId>)> {
    if dynamics.is_empty() {
        return None;
    }
    let (mut st, mut rest, mut changed, mut k) = (statics.to_vec(), Vec::new(), false, 0);
    for (i, s) in st.iter_mut().enumerate() {
        if *s != DYNAMIC {
            continue;
        }
        let v = *dynamics.get(k)?;
        let n = konst(c, first + k).filter(|n| !n.elements).and_then(|n| n.values.first()?.int()).map(|x| x.signed());
        k += 1;
        if let Some(n) = n.and_then(|n| i64::try_from(n).ok())
            && n >= POISON_INDEX
            && n < *shape.get(i)?
        {
            *s = n;
            changed = true;
            continue;
        }
        rest.push(v);
    }
    changed.then_some((st, rest))
}

/// `InsertOp::fold`
impl<'a> Fold<'a> for vector::InsertOp {
    fn fold(&self, ssa: &SsaCfg<'a>, op: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Vec<Folded>> {
        let stat = self.static_position.dense_values()?;
        // `insert %v, %d [] : T into T` → `%v`
        if stat.is_empty() && *ssa.value_type(self.value_to_store) == self.result {
            return value(self.value_to_store);
        }
        let shape = self.result.dims()?;
        // 常量动态下标先并进静态下标再看（MLIR 先原地并入、再继续折）
        let (stat, dynamics) = fold_constant_indices(&stat, &self.dynamic_position, c, 2, &shape).unwrap_or((stat, self.dynamic_position.clone()));
        // 下标链（`foldInsertUseChain`）是原地改写，在 `fold_in_place` 里做；这里先看 poison 下标
        if stat.contains(&POISON_INDEX) {
            return poisoned_attr();
        }
        // `foldDenseElementsAttrDestInsertOp`：目标是 dense 常量、插入的也是常量、位置全静态
        if !dynamics.is_empty() || stat.contains(&DYNAMIC) || is_scalable(&self.result) {
            return None;
        }
        let dest = konst(c, 1).filter(|k| k.elements)?;
        let src = konst(c, 0)?;
        let n = self.result.element_count()?;
        if n > 256 && ssa.uses(ssa.result(op, 0)).len() != 1 {
            return None;
        }
        if *src.ty.element_type() != *self.result.element_type() {
            return None;
        }
        // 线性位置：前几维的下标按行主序展开
        let mut stride = n;
        let mut at = 0usize;
        for (i, &p) in stat.iter().enumerate() {
            stride /= usize::try_from(*shape.get(i)?).ok()?.max(1);
            at += usize::try_from(p).ok()? * stride;
        }
        let count = if src.elements { src.ty.element_count()? } else { 1 };
        let mut values: Vec<_> = (0..n).map(|i| dest.at(i)).collect();
        for j in 0..count {
            *values.get_mut(at + j)? = src.at(j);
        }
        // 全部相同时是 splat（同 `DenseElementsAttr::get`）
        if values.iter().all(|v| *v == values[0]) {
            values.truncate(1);
        }
        attr(Const { ty: self.result.clone(), values, elements: true })
    }

    /// 原地：常量的动态下标并进静态下标（`extractInsertFoldConstantOp`）；目标是同一位置的 `insert` 时
    /// 改插进它的目标（`foldInsertUseChain`）
    fn fold_in_place(&self, ssa: &SsaCfg<'a>, _: OpId, c: &[Option<&Attribute<'_>>]) -> Option<Self> {
        let stat = self.static_position.dense_values()?;
        let shape = self.result.dims()?;
        let mut new = self.clone();
        let mut changed = false;
        if let Some((st, rest)) = fold_constant_indices(&stat, &self.dynamic_position, c, 2, &shape) {
            new.static_position = Attribute::dense_i64(&st);
            new.dynamic_position = rest;
            changed = true;
        }
        if let Some(inner) = def::<vector::InsertOp>(ssa, new.dest)
            && inner.static_position == new.static_position
            && inner.dynamic_position == new.dynamic_position
        {
            new.dest = inner.dest;
            changed = true;
        }
        changed.then_some(new)
    }
}

/// 整个是 poison
fn poisoned_attr() -> Option<Vec<Folded>> {
    Some(alloc::vec![Folded::Attr(super::ub::poison())])
}

/// 有可伸缩维
fn is_scalable(ty: &mlircontext::Type<'_>) -> bool {
    ty.shape().is_some_and(|s| s.iter().any(|d| matches!(d, mlircontext::Dim::Scalable(_))))
}
