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

use functable::Executor;
use mlircontext::{BlockId, OpId};
use mlirformat::dialects::memref;
use mlircontext::At;

use crate::analysis::BufferAliases;
use crate::{Pass, PassError, PassRewriter};

/// 把分配提出循环
#[derive(Default)]
pub struct BufferLoopHoisting;

impl BufferLoopHoisting {
    pub fn new() -> Self {
        Self
    }
}

/// 把分配往外提到支配块（不越过循环）
#[derive(Default)]
pub struct BufferHoisting;

impl<E: Executor + Sync> Pass<E> for BufferHoisting {
    fn name(&self) -> &str {
        "buffer-hoisting"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        hoist(rw, op, Mode::Dominate);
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
fn hoist(rw: &mut PassRewriter<'_, '_>, op: OpId, mode: Mode) {
    let ssa = rw.ssa();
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
        let target = placement(rw, a, mode);
        if let Some(before) = target {
            rw.move_to(a, At::Before(before));
        }
    }
}

impl<E: Executor + Sync> Pass<E> for BufferLoopHoisting {
    fn name(&self) -> &str {
        "buffer-loop-hoisting"
    }


    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        hoist(rw, op, Mode::Loop);
        Ok(())
    }
}

/// 分配 `a` 要挪到哪个 op 之前；不挪为 `None`
fn placement(rw: &mut PassRewriter<'_, '_>, a: OpId, mode: Mode) -> Option<OpId> {
    let home = rw.ssa().op(a).parent_block()?;
    let region = rw.ssa().block(home).parent()?;
    if !rw.dominators(region).reachable(home) {
        return None;
    }
    let ssa = rw.ssa();
    let v = ssa.op(a).results()[0];
    // 别名用处的公共支配块
    let mut blocks = alloc::vec![home];
    for x in BufferAliases::new(ssa, rw.behaviors(), rw.ctx()).aliases(v) {
        blocks.extend(ssa.value(x).uses().iter().filter_map(|u| ssa.op(u.op).parent_block()));
        blocks.extend(ssa.value(x).block());
    }
    // 动态大小等操作数所在块：取最里层的
    let sizes: Vec<BlockId> = ssa.op(a).operands().iter().filter_map(|&o| ssa.value(o).block()).collect();
    let alias_dominator = rw.nearest_common_dominator(&blocks);
    let mut dependency: Option<BlockId> = None;
    for b in sizes {
        if dependency.is_none_or(|d| rw.block_dominates(d, b)) {
            dependency = Some(b);
        }
    }
    // 上界（上游 `computeUpperBound`）
    let upper = match mode {
        Mode::Loop => dependency,
        Mode::Dominate => match (alias_dominator, dependency) {
            (Some(d), Some(dep)) if d != dep && rw.block_dominates(d, dep) => Some(dep),
            (d, None) => d,
            (d, _) => d,
        },
    };
    let mut current = home;
    let mut placement = home;
    loop {
        let Some(parent) = rw.ssa().block(current).parent_op() else { break };
        let Some(parent_block) = rw.ssa().op(parent).parent_block() else { break };
        if upper.is_some_and(|d| d == current || !rw.block_dominates(d, current)) {
            break;
        }
        let idom = rw.ssa().block(current).parent().and_then(|r| rw.dominators(r).idom(current));
        if let Some(i) = idom.filter(|&i| parent_block != i && rw.block_dominates(parent_block, i)) {
            current = i;
            if mode == Mode::Dominate {
                placement = i;
            }
            continue;
        }
        // 别名用处的公共支配块支配循环所在块：缓冲区不只在这个循环里用
        let escapes = mode == Mode::Loop && alias_dominator.is_some_and(|d| rw.block_dominates(d, parent_block));
        let h = BufferAliases::new(rw.ssa(), rw.behaviors(), rw.ctx());
        let legal = match mode {
            Mode::Loop => !escapes && h.sequential_loop(parent),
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
    let ssa = rw.ssa();
    core::iter::once(a).chain(ssa.op(a).ancestors()).find(|&o| ssa.op(o).parent_block() == Some(placement)).or_else(|| ssa.block(placement).last_op())
}
