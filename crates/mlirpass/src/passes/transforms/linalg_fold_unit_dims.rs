//! `LinalgFoldUnitExtentDims`：去掉 linalg / tensor op 里长度为 1 的维（MLIR 的 `-linalg-fold-unit-extent-dims`，
//! `Linalg/Transforms/DropUnitDims.cpp`）。
//!
//! 两段，同上游：先按后序逐 op 试一次 generic / pad 的去单位维规则（`walkAndApplyPatterns`），
//! 再用贪心驱动跑 init 挪进输入、降秩切片与相关规范化。选项 `use-rank-reducing-slices` 用降秩切片代替重排。
//! 规则在 `behaviors/rewrite/unit_dims.rs`。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::passes::Reifier;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter, RuleTable};

pub struct LinalgFoldUnitExtentDims {
    drop: RuleTable,
    behaviors: Behaviors,
    driver: Canonicalize,
}

impl Default for LinalgFoldUnitExtentDims {
    fn default() -> Self {
        Self::new(false)
    }
}

impl LinalgFoldUnitExtentDims {
    /// `slices` 即 `use-rank-reducing-slices`
    pub fn new(slices: bool) -> Self {
        let mut drop = RuleTable::new();
        drop.fold_unit_extent_dims(slices);
        let mut rules = RuleTable::new();
        rules.fold_unit_extent_dims_canonicalization(slices);
        Reifier::register_fold_empty(&mut rules);
        Reifier::register_resolve(&mut rules);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { drop, behaviors: Behaviors::upstream(), driver }
    }
}

impl Pass for LinalgFoldUnitExtentDims {
    fn name(&self) -> &str {
        "linalg-fold-unit-extent-dims"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).postorder();
        for o in ops {
            if o == root || !ssa.op(o).exists() {
                continue;
            }
            let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
            self.drop.apply(o, &mut rw);
        }
        self.driver.run(cx, ssa, root, exec)
    }
}
