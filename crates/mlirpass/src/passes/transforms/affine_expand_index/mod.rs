//! `AffineExpandIndexOps`：`affine.delinearize_index` / `affine.linearize_index` 展开成 arith 的除余、乘加
//! （MLIR 的 `-affine-expand-index-ops`，`AffineExpandIndexOps.cpp`）。
//!
//! 两条规则交给贪心驱动（同上游 `applyPatternsGreedily`：之后常量去重、提到入口块、折叠）。

mod builder;
mod delinearize;
mod linearize;

use builder::IndexBuilder;
use delinearize::LowerDelinearize;
use linearize::LowerLinearize;

use mlircontext::OpId;
use mlirformat::{Exec, SsaCfg};

use super::{Canonicalize, LoopInvariantCodeMotion};
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct AffineExpandIndexOps {
    driver: Canonicalize,
}

impl Default for AffineExpandIndexOps {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineExpandIndexOps {
    pub fn new() -> Self {
        let mut driver = Canonicalize::new();
        let mut rules = RuleTable::new();
        rules.add(LowerDelinearize).add(LowerLinearize);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for AffineExpandIndexOps {
    fn name(&self) -> &str {
        "affine-expand-index-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}
