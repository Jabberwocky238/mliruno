//! `AffineFoldMemRefAliasOps`：仿射读写的 memref 来自 subview / expand_shape / collapse_shape 时，改为直接访问源
//! （MLIR 的 `-affine-fold-memref-alias-ops`，`Affine/Transforms/FoldMemRefAliasOps.cpp`）。规则交给贪心驱动。

mod load;
mod store;

use functable::MultiThreadExecutor;
use load::LoadOfAlias;
use store::StoreOfAlias;

use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct AffineFoldMemRefAliasOps {
    driver: Canonicalize,
}

impl Default for AffineFoldMemRefAliasOps {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineFoldMemRefAliasOps {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(LoadOfAlias).add(StoreOfAlias);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for AffineFoldMemRefAliasOps {
    fn name(&self) -> &str {
        "affine-fold-memref-alias-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}
