//! vector 方言的折叠与常量物化（MLIR `VectorOps.cpp` 的各 `fold`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::{arith, ub, vector};

use super::arith::{filled, konst, poisoned, value};
use super::{Fold, FoldTable, Folded};

pub(super) fn register(t: &mut FoldTable) {
    t.add::<vector::BroadcastOp>();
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
