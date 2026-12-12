//! affine 方言的折叠（MLIR `AffineOps.cpp`）。常量用 `arith.constant` 物化（同上游 `AffineDialect::materializeConstant`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::affine;

use super::{Fold,  Folded};

/// `AffineApplyOp::fold`：结果就是某个维 / 符号时取对应操作数；操作数都是常量时算出来
impl<'a> Fold<'a> for affine::ApplyOp {
    fn fold(&self, _ssa: &SsaCfg<'a>, _op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        let map = AffineMap::try_from(&self.map).ok()?;
        let [expr] = &map.results[..] else { return None };
        match expr {
            AffineExpr::Dim(d) => return self.map_operands.get(*d as usize).map(|&v| vec![Folded::Value(v)]),
            AffineExpr::Sym(s) => return self.map_operands.get((map.dims + s) as usize).map(|&v| vec![Folded::Value(v)]),
            _ => {}
        }
        let values: Vec<Option<i64>> = consts.iter().map(|c| c.and_then(|a| i64::try_from(a.int().ok()?).ok())).collect();
        let folded = map.constant_fold(&values).ok()??;
        Some(vec![Folded::Attr(Attribute::of_int(folded[0].into(), Type::Index))])
    }
}

/// `AffineLinearizeIndexOp::fold`：没有下标为 0、只有一个下标就是它；下标与基都是常量时算出来
/// （不做上游把常量动态基并入静态基那一步）
impl<'a> Fold<'a> for affine::LinearizeIndexOp {
    fn fold(&self, _ssa: &SsaCfg<'a>, _op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        match &self.multi_index[..] {
            [] => return Some(vec![Folded::Attr(Attribute::of_int(0, Type::Index))]),
            [v] => return Some(vec![Folded::Value(*v)]),
            _ => {}
        }
        if !self.dynamic_basis.is_empty() {
            return None;
        }
        let idx: Vec<i64> = consts.get(..self.multi_index.len())?.iter().map(|c| c.and_then(|a| i64::try_from(a.int().ok()?).ok())).collect::<Option<_>>()?;
        let basis = self.static_basis.dense_values()?;
        let (mut result, mut stride) = (0i64, 1i64);
        for (len, i) in basis.iter().rev().zip(idx.iter().rev()) {
            result += i * stride;
            stride *= len;
        }
        // 没有外界时最外层下标没有对应的基
        if basis.len() < idx.len() {
            result += idx[0] * stride;
        }
        Some(vec![Folded::Attr(Attribute::of_int(result.into(), Type::Index))])
    }
}
