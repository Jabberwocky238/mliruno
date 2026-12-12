//! `ResolveShapedTypeResultDims`：把 `tensor.dim` / `memref.dim` 换成由定义 op 的操作数推出的大小
//! （MLIR 的 `-resolve-shaped-type-result-dims` / `-resolve-ranked-shaped-type-result-dims`，
//! `MemRef/Transforms/ResolveShapedTypeResultDims.cpp`）。
//!
//! 贪心驱动只跑 [`Reifier::register_resolve`] 的规则（连同折叠），同上游 `applyPatternsGreedily`。
//! 推形状的 op 覆盖见 `passes/reify.rs`。

use mlircontext::OpId;
use mlirformat::{Exec, SsaCfg};

use super::Canonicalize;
use crate::passes::Reifier;
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct ResolveShapedTypeResultDims {
    name: &'static str,
    driver: Canonicalize,
}

impl ResolveShapedTypeResultDims {
    /// `ranked_only`：只认 ranked 的写法（`-resolve-ranked-shaped-type-result-dims`）；两者规则相同，只是名字不同
    pub fn new(ranked_only: bool) -> Self {
        let mut rules = RuleTable::new();
        Reifier::register_resolve(&mut rules);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        let name = if ranked_only { "resolve-ranked-shaped-type-result-dims" } else { "resolve-shaped-type-result-dims" };
        Self { name, driver }
    }
}

impl Pass for ResolveShapedTypeResultDims {
    fn name(&self) -> &str {
        self.name
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}
