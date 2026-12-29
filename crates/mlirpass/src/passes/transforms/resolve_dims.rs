//! `ResolveShapedTypeResultDims`：把 `tensor.dim` / `memref.dim` 换成由定义 op 的操作数推出的大小
//! （MLIR 的 `-resolve-shaped-type-result-dims` / `-resolve-ranked-shaped-type-result-dims`，
//! `MemRef/Transforms/ResolveShapedTypeResultDims.cpp`）。
//!
//! 贪心驱动只跑 [`Reifier::register_resolve`] 的规则（连同折叠），同上游 `applyPatternsGreedily`。
//! 推形状的 op 覆盖见 `passes/reify.rs`。

use functable::MultiThreadExecutor;
use mlircontext::OpId;
use mlirformat::dialects::{scf, tensor};
use mlircontext::{Def, StaticSingleAssignment};

use super::Canonicalize;
use crate::passes::Reifier;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct ResolveShapedTypeResultDims {
    name: &'static str,
    driver: Canonicalize,
}

impl ResolveShapedTypeResultDims {
    /// `ranked_only`：只认 ranked 的写法（`-resolve-ranked-shaped-type-result-dims`）；两者规则相同，只是名字不同
    pub fn new(ranked_only: bool) -> Self {
        let mut rules = RuleTable::new();
        Reifier::register_resolve(&mut rules);
        rules.add(IterArgsToInitArgs);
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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

/// `tensor.dim` 的源是 `scf.forall` 的 `shared_outs` 块参数：换成对应的 init（上游 `IterArgsToInitArgs`；
/// 只认 forall，`scf.for` 的迭代参数在循环里可能变形）
struct IterArgsToInitArgs;

impl<'a> Rule<'a> for IterArgsToInitArgs {
    type Root = tensor::DimOp;

    fn rewrite(&self, x: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Def::Arg(block, k) = ssa.value(x.source).def() else { return false };
        let Some(parent) = ssa.block(block).parent_op() else { return false };
        let Some(forall) = ssa.op(parent).get::<scf::ForallOp>() else { return false };
        let n_ivs = ssa.block(block).args().len().saturating_sub(forall.outputs.len());
        let Some(&init) = (k as usize).checked_sub(n_ivs).and_then(|i| forall.outputs.get(i)) else { return false };
        rw.set_operand(op, 0, init);
        true
    }
}
