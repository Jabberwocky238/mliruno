//! `BufferDeallocationSimplification`：用缓冲区来源分析化简 `bufferization.dealloc`（MLIR 的
//! `-buffer-deallocation-simplification`，`BufferDeallocationSimplification.cpp`）：分析在开始时算一次，四条靠分析的规则
//! 加上 `dealloc` 的规范化规则交给贪心驱动（同时折叠、删死代码，region 化简为 normal）。

use alloc::sync::Arc;

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::behaviors::BufferOrigin;
use crate::{Behaviors, Pass, PassCx, PassError, RuleTable};

/// 化简 `bufferization.dealloc`
pub struct BufferDeallocationSimplification {
    behaviors: Behaviors,
}

impl Default for BufferDeallocationSimplification {
    fn default() -> Self {
        Self::new()
    }
}

impl BufferDeallocationSimplification {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for BufferDeallocationSimplification {
    fn name(&self) -> &str {
        "buffer-deallocation-simplification"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let origin = Arc::new(BufferOrigin::new(ssa, &self.behaviors, op));
        let mut driver = Canonicalize::new();
        let rules = driver.rules_mut();
        *rules = RuleTable::new();
        rules.dealloc_simplification(origin).dealloc_canonicalization();
        driver.run(cx, ssa, op, exec).map_err(|e| PassError::new(self.name(), e.to_string()))
    }
}
