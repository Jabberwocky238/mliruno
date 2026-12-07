//! affine 方言的折叠（MLIR `AffineOps.cpp`）。常量用 `arith.constant` 物化（同上游 `AffineDialect::materializeConstant`）。

use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AffineExpr, AffineMap, Attribute, OpId, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::{affine, arith};

use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<affine::ApplyOp>();
    t.materialize_with::<arith::Constant>("affine");
}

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
