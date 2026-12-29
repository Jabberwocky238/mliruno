//! affine 方言的折叠（MLIR `AffineOps.cpp`）。常量用 `arith.constant` 物化（同上游 `AffineDialect::materializeConstant`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, OpId, Ty, TypeData};
use mlirformat::{AffineExpr, AffineMap};
use StaticSingleAssignment;
use mlirformat::dialects::affine;

use super::{Fold,  Folded};

/// `AffineApplyOp::fold`：结果就是某个维 / 符号时取对应操作数；操作数都是常量时算出来
impl<'a> Fold<'a> for affine::ApplyOp {
    fn fold(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let map = AffineMap::try_from(&self.map).ok()?;
        let [expr] = &map.results[..] else { return None };
        match expr {
            AffineExpr::Dim(d) => return self.map_operands.get(*d as usize).map(|&v| vec![Folded::Value(v)]),
            AffineExpr::Sym(s) => return self.map_operands.get((map.dims + s) as usize).map(|&v| vec![Folded::Value(v)]),
            _ => {}
        }
        let values: Vec<Option<i64>> = consts.iter().map(|c| c.and_then(|a| a.as_i64())).collect();
        let folded = map.constant_fold(&values).ok()??;
        Some(vec![Folded::Attr(Attribute::of_int(folded[0].into(), Ty::INDEX))])
    }
}

/// `AffineLinearizeIndexOp::fold`：没有下标为 0、只有一个下标就是它；下标与基都是常量时算出来
/// （不做上游把常量动态基并入静态基那一步）
impl<'a> Fold<'a> for affine::LinearizeIndexOp {
    fn fold(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        match &self.multi_index[..] {
            [] => return Some(vec![Folded::Attr(Attribute::of_int(0, Ty::INDEX))]),
            [v] => return Some(vec![Folded::Value(*v)]),
            _ => {}
        }
        if !self.dynamic_basis.is_empty() {
            return None;
        }
        let idx: Vec<i64> = consts.get(..self.multi_index.len())?.iter().map(|c| c.and_then(|a| a.as_i64())).collect::<Option<_>>()?;
        let basis = self.static_basis.ints()?;
        let (mut result, mut stride) = (0i64, 1i64);
        for (len, i) in basis.iter().rev().zip(idx.iter().rev()) {
            result += i * stride;
            stride *= len;
        }
        // 没有外界时最外层下标没有对应的基
        if basis.len() < idx.len() {
            result += idx[0] * stride;
        }
        Some(vec![Folded::Attr(Attribute::of_int(result.into(), Ty::INDEX))])
    }
}

/// `AffineDelinearizeIndexOp::fold`：只有一个结果就是输入；输入是常量、基都是静态时逐位算出来
/// （不做上游把常量动态基并入静态基那一步）
impl<'a> Fold<'a> for affine::DelinearizeIndexOp {
    fn fold(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        if self.multi_index.len() == 1 {
            return Some(vec![Folded::Value(self.linear_index)]);
        }
        if !self.dynamic_basis.is_empty() {
            return None;
        }
        let mut high = i64::try_from(consts.first()?.as_ref()?.as_i64()?).ok()?;
        let basis = self.static_basis.ints()?;
        // 带外界时最外的基只是提示
        let basis = if basis.len() == self.multi_index.len() { &basis[1..] } else { &basis[..] };
        let mut out = Vec::with_capacity(self.multi_index.len());
        for &m in basis.iter().rev() {
            if m == 0 {
                return None;
            }
            out.push(Folded::Attr(Attribute::of_int(high.rem_euclid(m).into(), Ty::INDEX)));
            high = high.div_euclid(m);
        }
        out.push(Folded::Attr(Attribute::of_int(high.into(), Ty::INDEX)));
        out.reverse();
        Some(out)
    }
}

/// 上游 `AffineMap::partialConstantFold`：每个结果整体能算成常量就换成常量，否则原样保留；结果全是常量时一并给出
fn partial_constant_fold(map: &AffineMap, consts: &[Option<Attr>]) -> (AffineMap, Option<Vec<i64>>) {
    let values: Vec<Option<i64>> = consts.iter().map(|c| c.and_then(|a| a.as_i64())).collect();
    let folded: Vec<Option<i64>> = map.results.iter().map(|r| r.const_eval(map.dims, &values).ok().flatten()).collect();
    let results = map.results.iter().zip(&folded).map(|(r, f)| f.map_or_else(|| r.clone(), AffineExpr::Const)).collect();
    (AffineMap { dims: map.dims, syms: map.syms, results }, folded.into_iter().collect())
}

/// 上游 `foldMinMaxOp`：只剩一个符号且映射就是它时取该操作数；结果全是常量时取最小 / 最大值
fn fold_min_max(map: Attr, operands: &[mlircontext::ValueId], consts: &[Option<Attr>], min: bool) -> Option<Vec<Folded>> {
    let map = AffineMap::try_from(map).ok()?;
    let (folded, results) = partial_constant_fold(&map, consts);
    if folded.syms == 1 && folded.dims == 0 && folded.results == [AffineExpr::Sym(0)] {
        return Some(vec![Folded::Value(operands[0])]);
    }
    let rs = results?;
    let v = if min { rs.iter().min() } else { rs.iter().max() }?;
    Some(vec![Folded::Attr(Attribute::of_int((*v).into(), Ty::INDEX))])
}

/// 上游 `foldMinMaxOp` 的原地部分：结果不全是常量时，把常量代进去的映射写回
fn min_max_in_place(map: Attr, consts: &[Option<Attr>]) -> Option<Attr> {
    let old = AffineMap::try_from(map).ok()?;
    let (folded, results) = partial_constant_fold(&old, consts);
    (results.is_none() && folded != old).then(|| Attribute::from(&folded))
}

impl<'a> Fold<'a> for affine::MinOp {
    fn fold(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        fold_min_max(&self.map, &self.operands, consts, true)
    }

    fn fold_in_place(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Self> {
        min_max_in_place(&self.map, consts).map(|map| affine::MinOp { map, ..self.clone() })
    }
}

impl<'a> Fold<'a> for affine::MaxOp {
    fn fold(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        fold_min_max(&self.map, &self.operands, consts, false)
    }

    fn fold_in_place(&self, _ssa: &StaticSingleAssignment<'_>, _op: OpId, consts: &[Option<Attr>]) -> Option<Self> {
        min_max_in_place(&self.map, consts).map(|map| affine::MaxOp { map, ..self.clone() })
    }
}
