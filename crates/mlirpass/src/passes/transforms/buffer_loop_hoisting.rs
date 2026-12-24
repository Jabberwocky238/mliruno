//! `BufferLoopHoisting`：把循环里的分配挪到循环外（MLIR 的 `-buffer-loop-hoisting`，`BufferOptimizations.cpp` 的
//! `BufferAllocationHoisting<BufferAllocationLoopHoistingState>`）。
//!
//! 对每个 `memref.alloc` / `memref.alloca`：从所在块往外走，越过的外层 op 要是顺序循环（会绕回自身、没有并行 region），
//! 且缓冲区的别名都只在这个循环里用到（别名用处的公共支配块不支配循环所在块）；分配用到的动态大小所在块是上界。
//! 最后挪到落脚块里包住原位置的那个 op 之前。别名沿视图类 op（subview、cast、reshape 一类）与 region 分支的
//! 传值（循环初值、yield 等）传播（上游 `BufferViewFlowAnalysis` 的近似）。
//!
//! `BufferHoisting`（`-buffer-hoisting`，上游 `BufferAllocationHoistingState`）同一套流程，规则不同：只提 `memref.alloc`，
//! 往支配块挪、越过非循环的控制流 op，上界取别名用处的公共支配块与操作数所在块里靠里的那个。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, Traits, ValueId};
use mlirformat::dialects::memref;
use mlirformat::{At, SsaCfg};

use super::block_dominance::BlockDominance;
use crate::{Behaviors, BranchCx, Pass, PassCx, PassError};

/// 把分配提出循环
pub struct BufferLoopHoisting {
    behaviors: Behaviors,
}

impl Default for BufferLoopHoisting {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl BufferLoopHoisting {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 把分配往外提到支配块（不越过循环）
pub struct BufferHoisting {
    behaviors: Behaviors,
}

impl Default for BufferHoisting {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for BufferHoisting {
    fn name(&self) -> &str {
        "buffer-hoisting"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        hoist(cx, ssa, op, &self.behaviors, Mode::Dominate);
        Ok(())
    }
}

/// 提升的规则（上游的两种 `StateT`）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `BufferAllocationLoopHoistingState`：只越过顺序循环
    Loop,
    /// `BufferAllocationHoistingState`：往支配块挪，不越过循环
    Dominate,
}

/// 对 `op` 里的各个函数，按 `mode` 挪分配
fn hoist(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, op: OpId, behaviors: &Behaviors, mode: Mode) {
    let allocs: Vec<OpId> = {
        // 同上游按 func.func 跑：给的是外层 op 时处理其中的各个函数
        let all: Vec<OpId> = ssa.op(op).preorder().filter(|&o| core::iter::once(o).chain(ssa.op(o).ancestors()).any(|p| ssa.op(p).is::<mlirformat::dialects::func::FuncOp>())).collect();
        let mut v: Vec<OpId> = all.iter().copied().filter(|&o| ssa.op(o).is::<memref::AllocOp>()).collect();
        // `memref.alloca` 只做循环外提（它的 `HoistingKind` 只有 Loop）
        if mode == Mode::Loop {
            v.extend(all.iter().copied().filter(|&o| ssa.op(o).is::<memref::AllocaOp>()));
        }
        v
    };
    for a in allocs {
        let target = Hoisting { ssa: &*ssa, behaviors, ctx: cx.ctx() }.placement(a, mode);
        if let Some(before) = target {
            ssa.op_mut(a).move_to(At::Before(before));
        }
    }
}

impl Pass for BufferLoopHoisting {
    fn name(&self) -> &str {
        "buffer-loop-hoisting"
    }


    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        hoist(cx, ssa, op, &self.behaviors, Mode::Loop);
        Ok(())
    }
}

/// 一个分配的落脚点计算（别名分析 [`aliases`](Self::aliases) 也给 `promote-buffers-to-stack` 用）
pub(super) struct Hoisting<'r, 'a> {
    ssa: &'r SsaCfg<'a>,
    behaviors: &'r Behaviors,
    ctx: &'r mlircontext::Context,
}

impl<'r, 'a> Hoisting<'r, 'a> {
    pub(super) fn new(ssa: &'r SsaCfg<'a>, behaviors: &'r Behaviors, ctx: &'r mlircontext::Context) -> Self {
        Self { ssa, behaviors, ctx }
    }

    fn dom(&self) -> BlockDominance<'r, 'a> {
        BlockDominance::new(self.ssa)
    }

    /// 已知的控制流 op（region 分支）
    pub(super) fn known_control_flow(&self, op: OpId) -> bool {
        self.behaviors.region().is_branch_op(self.ssa, op)
    }

    /// 顺序循环：region 能绕回自身，且没有并行 region
    pub(super) fn sequential_loop(&self, op: OpId) -> bool {
        !self.ctx.has_trait(self.ssa.op(op).data(), Traits::HAS_PARALLEL_REGION) && self.behaviors.region().has_loop(self.ssa, op)
    }

    /// 循环（上游 `isLoop`：`LoopLikeOpInterface` 或 region 能绕回自身）
    fn is_loop(&self, op: OpId) -> bool {
        // 实现 `LoopLikeOpInterface` 但 region 不绕回的并行循环按名字补上
        self.behaviors.region().has_loop(self.ssa, op) || matches!(self.ssa.op(op).name(), "scf.parallel" | "scf.forall" | "affine.parallel" | "affine.for" | "scf.for" | "scf.while")
    }

    /// 与 `v` 别名的值（含自身）
    pub(super) fn aliases(&self, v: ValueId) -> Vec<ValueId> {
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

    /// 分配 `a` 要挪到哪个 op 之前；不挪为 `None`
    fn placement(&self, a: OpId, mode: Mode) -> Option<OpId> {
        let ssa = self.ssa;
        let dom = self.dom();
        let home = ssa.op(a).parent_block()?;
        if !dom.reachable(home) {
            return None;
        }
        let v = ssa.op(a).result(0);
        // 别名用处的公共支配块
        let mut blocks = alloc::vec![home];
        for x in self.aliases(v) {
            blocks.extend(ssa.value(x).uses().iter().filter_map(|u| ssa.op(u.op).parent_block()));
            blocks.extend(ssa.value(x).block());
        }
        let alias_dominator = dom.nearest_common(&blocks);
        // 动态大小等操作数所在块：取最里层的
        let mut dependency: Option<BlockId> = None;
        for &o in ssa.op(a).operands() {
            let Some(b) = ssa.value(o).block() else { continue };
            if dependency.is_none_or(|d| dom.dominates(d, b)) {
                dependency = Some(b);
            }
        }
        // 上界（上游 `computeUpperBound`）
        let upper = match mode {
            Mode::Loop => dependency,
            Mode::Dominate => match (alias_dominator, dependency) {
                (Some(d), Some(dep)) if dom.properly_dominates(d, dep) => Some(dep),
                (d, None) => d,
                (d, _) => d,
            },
        };
        let mut current = home;
        let mut placement = home;
        loop {
            let Some(parent) = ssa.block(current).parent_op() else { break };
            let Some(parent_block) = ssa.op(parent).parent_block() else { break };
            if upper.is_some_and(|d| !dom.properly_dominates(d, current)) {
                break;
            }
            let idom = dom.idom(current);
            if let Some(i) = idom.filter(|&i| dom.properly_dominates(parent_block, i)) {
                current = i;
                if mode == Mode::Dominate {
                    placement = i;
                }
                continue;
            }
            let legal = match mode {
                Mode::Loop => self.sequential_loop(parent) && !alias_dominator.is_some_and(|d| dom.dominates(d, parent_block)),
                Mode::Dominate => !self.is_loop(parent),
            };
            if !self.known_control_flow(parent) || !legal {
                break;
            }
            current = parent_block;
            placement = parent_block;
        }
        if placement == home {
            return None;
        }
        // 落脚块里包住原位置的 op
        core::iter::once(a).chain(ssa.op(a).ancestors()).find(|&o| ssa.op(o).parent_block() == Some(placement)).or_else(|| ssa.block(placement).last_op())
    }
}
