//! `LinalgFoldIntoElementwise`：`linalg.elementwise` 的输入由 `linalg.transpose` / `linalg.broadcast` 产生时，
//! 直接读生产者的输入，把生产者输入的 indexing map 与本 op 的 map 复合（对应 MLIR 的 `-linalg-fold-into-elementwise`）。
//!
//! - 本 op 该输入的 map 须是投影置换（同上游）。
//! - 之后同上游的贪心驱动：删掉不再用到的生产者等（没有规则的 [`Canonicalize`]）。

use alloc::vec::Vec;

use functable::Executor;
use crate::consts::CtxBuild;
use mlircontext::{Op as _, OpId};
use mlirformat::dialects::linalg::{self, NamedStructured};

use super::linalg_morph::{move_body, place, replace};
use super::Canonicalize;
use crate::{Pass, PassRewriter, PassError, RuleTable};

pub struct LinalgFoldIntoElementwise {
    driver: Canonicalize,
}

impl Default for LinalgFoldIntoElementwise {
    fn default() -> Self {
        Self::new()
    }
}

impl LinalgFoldIntoElementwise {
    pub fn new() -> Self {
        let driver = Canonicalize::with_rules(RuleTable::new());
        Self { driver }
    }
}

impl<E: Executor + Sync> Pass<E> for LinalgFoldIntoElementwise {
    fn name(&self) -> &str {
        "linalg-fold-into-elementwise"
    }

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let work: Vec<OpId> = rw.ssa().op(root).preorder().filter(|&o| o != root && rw.ssa().op(o).is::<linalg::Elementwise>()).collect();
        for op in work {
            // 折完的新 op 可能还能再折（生产者的输入又是 transpose / broadcast 的结果）
            let mut cur = op;
            while let Some(new) = Self::fold(rw, cur) {
                cur = new;
            }
        }
        self.driver.run(exec, rw, root)
    }
}

impl LinalgFoldIntoElementwise {
    /// 折了返回新 op
    fn fold(rw: &mut PassRewriter<'_, '_>, op: OpId) -> Option<OpId> {
        let ctx = rw.ctx();
        let e = rw.ssa().op(op).get::<linalg::Elementwise>()?;
        let parts = rw.behaviors().generalize().parts(rw.ssa(), op)?;
        let maps = parts.maps_of(rw.ssa());
        let (mut inputs, mut new_maps, mut changed) = (Vec::new(), Vec::new(), false);
        for (i, &v) in e.inputs.iter().enumerate() {
            let producer = rw.ssa().value(v).defining_op().filter(|_| maps[i].is_projected_permutation());
            // 生产者的输入及其 map
            let from = producer.and_then(|d| {
                
                if let Some(t) = rw.ssa().op(d).get::<linalg::Transpose>() {
                    {
                        let q = t.parts(rw.ssa());
                        q.maps.map(|m| (q.inputs[0], m[0].clone()))
                    }
                } else if let Some(b) = rw.ssa().op(d).get::<linalg::Broadcast>() {
                    {
                        let q = b.parts(rw.ssa());
                        q.maps.map(|m| (q.inputs[0], m[0].clone()))
                    }
                } else {
                    None
                }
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
        let new = linalg::Elementwise { inputs, outputs: e.outputs.clone(), kind: e.kind, indexing_maps: Some(ctx.affine_maps(&new_maps)), result_tensors: e.result_tensors.clone(), ..Default::default() };
        let new = place(rw, new.to_op(rw.ctx()), op);
        move_body(rw, e.region, new);
        replace(rw, op, new);
        Some(new)
    }
}
