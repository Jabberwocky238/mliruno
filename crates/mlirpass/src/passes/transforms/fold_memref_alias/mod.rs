//! `FoldMemRefAliasOps`：读写、拷贝、vector 传输的 memref 来自 subview / expand_shape / collapse_shape 时改为直接访问源，
//! 并把 `subview(subview(x))` 合成一个（MLIR 的 `-fold-memref-alias-ops`，`MemRef/Transforms/FoldMemRefAliasOps.cpp`）。
//! 规则交给贪心驱动。

mod access;
mod alias;
mod copy;
mod subview;
mod transfer;

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

pub struct FoldMemRefAliasOps {
    driver: Canonicalize,
}

impl Default for FoldMemRefAliasOps {
    fn default() -> Self {
        Self::new()
    }
}

impl FoldMemRefAliasOps {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        access::register(&mut rules);
        transfer::register(&mut rules);
        copy::register(&mut rules);
        rules.add(subview::SubViewOfSubView);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl Pass for FoldMemRefAliasOps {
    fn name(&self) -> &str {
        "fold-memref-alias-ops"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}
