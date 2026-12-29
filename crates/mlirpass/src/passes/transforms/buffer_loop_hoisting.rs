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
use mlircontext::{BlockId, OpId};
use mlirformat::dialects::memref;
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::{BlockDominance, BufferAliases};
use crate::{Behaviors, Pass, PassCx, PassError};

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

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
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
fn hoist(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, behaviors: &Behaviors, mode: Mode) {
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
        let target = placement(&BufferAliases::new(ssa, behaviors, cx.ctx()), a, mode);
        if let Some(before) = target {
            ssa.op_mut(a).move_to(At::Before(before));
        }
    }
}

impl Pass for BufferLoopHoisting {
    fn name(&self) -> &str {
        "buffer-loop-hoisting"
    }


    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        hoist(cx, ssa, op, &self.behaviors, Mode::Loop);
        Ok(())
    }
}

/// 分配 `a` 要挪到哪个 op 之前；不挪为 `None`
fn placement(h: &BufferAliases<'_, '_>, a: OpId, mode: Mode) -> Option<OpId> {
    let ssa = h.ssa;
    let dom = BlockDominance::new(h.ssa);
    let home = ssa.op(a).parent_block()?;
    if !dom.reachable(home) {
        return None;
    }
    let v = ssa.op(a).results()[0];
    // 别名用处的公共支配块
    let mut blocks = alloc::vec![home];
    for x in h.aliases(v) {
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
            Mode::Loop => h.sequential_loop(parent) && !alias_dominator.is_some_and(|d| dom.dominates(d, parent_block)),
            Mode::Dominate => !h.is_loop(parent),
        };
        if !h.known_control_flow(parent) || !legal {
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
