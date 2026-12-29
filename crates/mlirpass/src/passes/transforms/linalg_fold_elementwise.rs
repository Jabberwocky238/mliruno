//! `LinalgFoldIntoElementwise`：`linalg.elementwise` 的输入由 `linalg.transpose` / `linalg.broadcast` 产生时，
//! 直接读生产者的输入，把生产者输入的 indexing map 与本 op 的 map 复合（对应 MLIR 的 `-linalg-fold-into-elementwise`）。
//!
//! - 本 op 该输入的 map 须是投影置换（同上游）。
//! - 之后同上游的贪心驱动：删掉不再用到的生产者等（没有规则的 [`Canonicalize`]）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Op as _, OpId};
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlircontext::StaticSingleAssignment;

use super::linalg_generalize::{GeneralizeTable, maps_of};
use super::linalg_morph::{maps_attr, move_body, place, replace};
use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct LinalgFoldIntoElementwise {
    table: GeneralizeTable,
    driver: Canonicalize,
}

impl Default for LinalgFoldIntoElementwise {
    fn default() -> Self {
        Self::new()
    }
}

impl LinalgFoldIntoElementwise {
    pub fn new() -> Self {
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = RuleTable::new();
        Self { table: GeneralizeTable::upstream(), driver }
    }
}

impl Pass for LinalgFoldIntoElementwise {
    fn name(&self) -> &str {
        "linalg-fold-into-elementwise"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let work: Vec<OpId> = ssa.op(root).preorder().filter(|&o| o != root && ssa.op(o).is::<linalg::Elementwise>()).collect();
        for op in work {
            // 折完的新 op 可能还能再折（生产者的输入又是 transpose / broadcast 的结果）
            let mut cur = op;
            while let Some(new) = self.fold(cx, ssa, cur) {
                cur = new;
            }
        }
        self.driver.run(cx, ssa, root, exec)
    }
}

impl LinalgFoldIntoElementwise {
    /// 折了返回新 op
    fn fold(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Option<OpId> {
        let ctx = cx.ctx();
        let e = ssa.op(op).get::<linalg::Elementwise>()?;
        let parts = self.table.parts(ssa, op)?;
        let maps = maps_of(ssa, &parts);
        let (mut inputs, mut new_maps, mut changed) = (Vec::new(), Vec::new(), false);
        for (i, &v) in e.inputs.iter().enumerate() {
            let producer = ssa.value(v).defining_op().filter(|_| maps[i].is_projected_permutation());
            // 生产者的输入及其 map
            let from = producer.and_then(|d| {
                let p = if let Some(t) = ssa.op(d).get::<linalg::Transpose>() {
                    {
                        let q = t.parts(ssa);
                        q.maps.map(|m| (q.inputs[0], m[0].clone()))
                    }
                } else if let Some(b) = ssa.op(d).get::<linalg::Broadcast>() {
                    {
                        let q = b.parts(ssa);
                        q.maps.map(|m| (q.inputs[0], m[0].clone()))
                    }
                } else {
                    None
                };
                p
            });
            match from {
                Some((input, m)) => {
                    inputs.push(input);
                    new_maps.push(m.compose(&maps[i]));
                    changed = true;
                }
                None => {
                    inputs.push(v);
                    new_maps.push(maps[i].clone());
                }
            }
        }
        if !changed {
            return None;
        }
        new_maps.extend(maps.last().cloned());
        let new = linalg::Elementwise { inputs, outputs: e.outputs.clone(), kind: e.kind.clone(), indexing_maps: Some(maps_attr(ctx, &new_maps)), result_tensors: e.result_tensors.clone(), ..Default::default() };
        let new = place(cx, ssa, "elementwise", new.state(ssa.ctx()), op);
        move_body(ssa, e.region, new);
        replace(ssa, op, new);
        Some(new)
    }
}
