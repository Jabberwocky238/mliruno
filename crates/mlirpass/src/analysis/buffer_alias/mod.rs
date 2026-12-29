//! 缓冲区（memref）的别名 [`BufferAliases`]：经视图 op 与 region 分支传到哪些值；另答包着它的 op 是不是循环。
//! 缓冲区外提、改栈分配、缩短生命期用。llvm 层的访存重叠见 [`FuncAlias`](super::FuncAlias)。

use alloc::vec::Vec;

use mlircontext::{OpId, Traits, ValueId};
use mlirformat::dialects::memref;
use mlircontext::StaticSingleAssignment;

use crate::{Behaviors, BranchCx};

/// 缓冲区的别名，与包着它的控制流是什么
pub(crate) struct BufferAliases<'r, 'a> {
    pub(crate) ssa: &'r StaticSingleAssignment<'a>,
    pub(crate) behaviors: &'r Behaviors,
    pub(crate) ctx: &'r mlircontext::Context,
}

impl<'r, 'a> BufferAliases<'r, 'a> {
    pub(crate) fn new(ssa: &'r StaticSingleAssignment<'a>, behaviors: &'r Behaviors, ctx: &'r mlircontext::Context) -> Self {
        Self { ssa, behaviors, ctx }
    }

    /// 已知的控制流 op（region 分支）
    pub(crate) fn known_control_flow(&self, op: OpId) -> bool {
        self.behaviors.region().is_branch_op(self.ssa, op)
    }

    /// 顺序循环：region 能绕回自身，且没有并行 region
    pub(crate) fn sequential_loop(&self, op: OpId) -> bool {
        !self.ctx.has_trait(self.ssa.op(op).data(), Traits::HAS_PARALLEL_REGION) && self.behaviors.region().has_loop(self.ssa, op)
    }

    /// 循环（上游 `isLoop`：`LoopLikeOpInterface` 或 region 能绕回自身）
    pub(crate) fn is_loop(&self, op: OpId) -> bool {
        // 实现 `LoopLikeOpInterface` 但 region 不绕回的并行循环按名字补上
        self.behaviors.region().has_loop(self.ssa, op) || matches!(self.ssa.op(op).name(), "scf.parallel" | "scf.forall" | "affine.parallel" | "affine.for" | "scf.for" | "scf.while")
    }

    /// 与 `v` 别名的值（含自身）
    pub(crate) fn aliases(&self, v: ValueId) -> Vec<ValueId> {
        let ssa = self.ssa;
        let none = |_: ValueId| None;
        let cx = BranchCx::new(ssa, &none, false);
        let table = self.behaviors.region();
        let mut out = alloc::vec![v];
        let mut i = 0;
        while i < out.len() {
            let x = out[i];
            i += 1;
            for u in ssa.value(x).uses().to_vec() {
                let user = ssa.op(u.op);
                let view = user.is::<memref::SubViewOp>()
                    || user.is::<memref::CastOp>()
                    || user.is::<memref::ExpandShapeOp>()
                    || user.is::<memref::CollapseShapeOp>()
                    || user.is::<memref::ReinterpretCastOp>()
                    || user.is::<memref::ViewOp>()
                    || user.is::<memref::TransposeOp>()
                    || user.is::<memref::MemorySpaceCastOp>()
                    || user.is::<memref::ReshapeOp>()
                    || user.is::<memref::AssumeAlignmentOp>();
                let mut next: Vec<ValueId> = Vec::new();
                if view && u.index == 0 {
                    next.extend(user.results().iter().copied());
                }
                // region 分支：用处是分支 op 自己（入口操作数）或它某个 region 的终结符
                let owners = core::iter::once(u.op).chain(user.parent_op());
                for p in owners {
                    let Some(map) = table.operand_inputs(&cx, p) else { continue };
                    for ((o, k), inputs) in map {
                        if o == u.op && k == u.index as usize {
                            next.extend(inputs);
                        }
                    }
                }
                for n in next {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
        out
    }
}
