//! 导出 LLVM IR 前的两个准备 pass（MLIR `UseDefaultVisibilityPass.cpp`、`LegalizeForExport.cpp`）：
//!
//! - `UseDefaultVisibility`（`-llvm-use-default-visibility`）：可见性是 default 的 `llvm.func` / `llvm.mlir.global` /
//!   `llvm.mlir.ifunc` / `llvm.mlir.alias` 改成给定的可见性（给的是 default 时不动）；
//! - `LegalizeForExport`（`-llvm-legalize-for-export`）：LLVM IR 不允许终结符多次跳到同一个带参数的块，后面的几次
//!   各改成跳到新建在 region 末尾的中转块，中转块带同样的参数、`llvm.br` 到原块。上游接着做的 DI 表达式合法化
//!   这里还没有。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, Traits};
use mlirformat::dialects::llvm::{self, Visibility};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 默认可见性改成给定的
pub struct UseDefaultVisibility {
    behaviors: Behaviors,
    visibility: Visibility,
}

impl UseDefaultVisibility {
    pub fn new(visibility: Visibility) -> Self {
        Self { behaviors: Behaviors::upstream(), visibility }
    }
}

impl Pass for UseDefaultVisibility {
    fn name(&self) -> &str {
        "llvm-use-default-visibility"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if self.visibility == Visibility::Default {
            return Ok(());
        }
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let v = Some(self.visibility);
        let default = |x: Option<Visibility>| x.unwrap_or(Visibility::Default) == Visibility::Default;
        for o in ops {
            let ssa = rw.ssa();
            if let Some(mut x) = ssa.op(o).get::<llvm::LLVMFuncOp>() {
                if default(x.visibility_) {
                    x.visibility_ = v;
                    rw.update(o, &x);
                }
            } else if let Some(mut x) = ssa.op(o).get::<llvm::GlobalOp>() {
                if default(x.visibility_) {
                    x.visibility_ = v;
                    rw.update(o, &x);
                }
            } else if let Some(mut x) = ssa.op(o).get::<llvm::IFuncOp>() {
                if default(x.visibility_) {
                    x.visibility_ = v;
                    rw.update(o, &x);
                }
            } else if let Some(mut x) = ssa.op(o).get::<llvm::AliasOp>()
                && default(x.visibility_)
            {
                x.visibility_ = v;
                rw.update(o, &x);
            }
        }
        Ok(())
    }
}

/// 导出前的合法化
pub struct LegalizeForExport {
    behaviors: Behaviors,
}

impl LegalizeForExport {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for LegalizeForExport {
    fn default() -> Self {
        Self::new()
    }
}

impl Pass for LegalizeForExport {
    fn name(&self) -> &str {
        "llvm-legalize-for-export"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 终结符、要改的后继位置、新的中转块
        let mut plan: Vec<(OpId, usize, BlockId)> = Vec::new();
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for o in ops {
            for r in rw.ssa().op(o).regions().to_vec() {
                for b in rw.ssa().region(r).blocks().to_vec() {
                    let Some(t) = rw.ssa().block(b).last_op() else { continue };
                    if !rw.ctx().has_trait(rw.ssa().op(t).data(), Traits::IS_TERMINATOR) {
                        continue;
                    }
                    // 同一后继按首次出现的先后，后面再出现的位置各建一个中转块
                    let succs = rw.ssa().op(t).successors().to_vec();
                    let mut seen: Vec<BlockId> = Vec::new();
                    for (i, s) in succs.into_iter().enumerate() {
                        if rw.ssa().block(s).args().is_empty() {
                            continue;
                        }
                        if !seen.contains(&s) {
                            seen.push(s);
                            continue;
                        }
                        let dummy = rw.add_block(r);
                        let types: Vec<_> = rw.ssa().block(s).args().iter().map(|&a| rw.ssa().value(a).ty()).collect();
                        let args: Vec<_> = types.into_iter().map(|t| rw.add_arg(dummy, t)).collect();
                        rw.create_at(&llvm::BrOp { dest: s, dest_operands: args, ..Default::default() }, At::End(dummy));
                        plan.push((t, i, dummy));
                    }
                }
            }
        }
        drop(rw);
        for (t, i, b) in plan {
            ssa.op_mut(t).set_successor(i, b);
        }
        Ok(())
    }
}
