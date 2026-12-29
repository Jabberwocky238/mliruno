//! `EmptyTensorToAllocTensor`：`tensor.empty` 换成 `bufferization.alloc_tensor`（MLIR 的 `-empty-tensor-to-alloc-tensor`）。
//! 同上游用贪心驱动（`applyPatternsGreedily`：自底向上，顺带折叠、删死代码）跑这一条规则。

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlirformat::dialects::{bufferization, tensor};
use mlircontext::StaticSingleAssignment;

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// `tensor.empty` → `bufferization.alloc_tensor`
pub struct EmptyTensorToAllocTensor {
    driver: Canonicalize,
}

impl Default for EmptyTensorToAllocTensor {
    fn default() -> Self {
        let mut driver = Canonicalize::new().top_down(false);
        let mut rules = RuleTable::new();
        rules.add(EmptyToAlloc);
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl EmptyTensorToAllocTensor {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for EmptyTensorToAllocTensor {
    fn name(&self) -> &str {
        "empty-tensor-to-alloc-tensor"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// 改写规则：`tensor.empty(%d..)` → `bufferization.alloc_tensor(%d..)`
struct EmptyToAlloc;

impl<'a> Rule<'a> for EmptyToAlloc {
    type Root = tensor::EmptyOp;

    fn rewrite(&self, r: &tensor::EmptyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let result_ty = r.result;
        let v = rw.create_value(&bufferization::AllocTensorOp { dynamic_sizes: r.dynamic_sizes.clone(), result: result_ty, ..Default::default() }, op);
        rw.replace(op, &[v]);
        true
    }
}
