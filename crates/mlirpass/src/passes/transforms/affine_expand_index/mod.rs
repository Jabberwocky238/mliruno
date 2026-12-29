//! `AffineExpandIndexOps`：`affine.delinearize_index` / `affine.linearize_index` 展开成 arith 的除余、乘加
//! （MLIR 的 `-affine-expand-index-ops`，`AffineExpandIndexOps.cpp`）。
//!
//! [`AffineExpandIndexOps::as_affine`] 则展开成合并、折叠过的 `affine.apply`（MLIR 的 `-affine-expand-index-ops-as-affine`，
//! `AffineExpandIndexOpsAsAffine.cpp`），向量逐元素展开。
//!
//! 两条规则交给贪心驱动（同上游 `applyPatternsGreedily`：之后常量去重、提到入口块、折叠）。

mod as_affine_delinearize;
mod as_affine_linearize;
mod builder;
mod delinearize;
mod linearize;
mod unroll;

use functable::MultiThreadExecutor;
use as_affine_delinearize::DelinearizeAsAffine;
use as_affine_linearize::LinearizeAsAffine;
use builder::IndexBuilder;
use delinearize::LowerDelinearize;
use linearize::LowerLinearize;
use unroll::VectorUnroll;

use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::{Canonicalize, LoopInvariantCodeMotion};
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct AffineExpandIndexOps {
    driver: Canonicalize,
    as_affine: bool,
}

impl Default for AffineExpandIndexOps {
    fn default() -> Self {
        Self::new()
    }
}

impl AffineExpandIndexOps {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(LowerDelinearize).add(LowerLinearize);
        Self::with(rules, false)
    }

    /// 展开成 `affine.apply`（`-affine-expand-index-ops-as-affine`）
    pub fn as_affine() -> Self {
        let mut rules = RuleTable::new();
        rules.add(DelinearizeAsAffine).add(LinearizeAsAffine);
        Self::with(rules, true)
    }

    fn with(rules: RuleTable, as_affine: bool) -> Self {
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver, as_affine }
    }
}

impl Pass for AffineExpandIndexOps {
    fn name(&self) -> &str {
        if self.as_affine { "affine-expand-index-ops-as-affine" } else { "affine-expand-index-ops" }
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}
