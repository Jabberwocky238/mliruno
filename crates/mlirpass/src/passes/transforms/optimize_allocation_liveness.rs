//! `OptimizeAllocationLiveness`：把释放挪到缓冲区（含别名）最后一次使用之后（MLIR 的 `-optimize-allocation-liveness`，
//! `OptimizeAllocationLiveness.cpp`）。
//!
//! 对每个只分配一个缓冲区的 op：它恰有一个带释放副作用的使用者、且与分配在同一个块时，找出别名的全部使用者
//! （释放除外）在分配所在块里的祖先，取执行最晚的那个，把释放挪到它后面。别名沿视图类 op 与 region 分支传播
//! （与 `buffer-loop-hoisting` 共用，上游 `BufferViewFlowAnalysis` 的近似）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, ValueId};
use mlirformat::dialects::func;
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::BufferAliases;
use crate::behaviors::MemEffects;
use mlirformat::AccessKind;
use crate::{Behaviors, Pass, PassCx, PassError};

/// 释放挪到最后一次使用之后
pub struct OptimizeAllocationLiveness {
    behaviors: Behaviors,
}

impl Default for OptimizeAllocationLiveness {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for OptimizeAllocationLiveness {
    fn name(&self) -> &str {
        "optimize-allocation-liveness"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 上游锚定 func.func；这里对 `op` 里（含自身）的每个有函数体的函数各做一遍
        let funcs: Vec<OpId> = ssa.op(op).preorder().into_iter().filter(|&o| ssa.op(o).get::<func::FuncOp>().is_some_and(|f| !ssa.region(f.body).blocks().is_empty())).collect();
        for f in funcs {
            self.func(cx, ssa, f);
        }
        Ok(())
    }
}

impl OptimizeAllocationLiveness {
    fn func(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
        let effects = cx.dialects();
        let allocs: Vec<OpId> = ssa.op(op).preorder().into_iter().filter(|&o| o != op).collect();
        for a in allocs {
            if !ssa.op(a).exists() {
                continue;
            }
            let Some(es) = effects.effects(cx.ctx(), ssa, a) else { continue };
            if !es.iter().any(|e| e.kind == AccessKind::Alloc) {
                continue;
            }
            let results: Vec<ValueId> = es.iter().filter(|e| e.kind == AccessKind::Alloc).filter_map(|e| e.addr).filter(|v| ssa.value(*v).defining_op() == Some(a)).collect();
            let [res] = results[..] else { continue };
            // 唯一一个带释放副作用的使用者
            let mut free = None;
            let mut many = false;
            for u in ssa.value(res).uses() {
                let Some(ue) = effects.effects(cx.ctx(), ssa, u.op) else { continue };
                for _ in ue.iter().filter(|e| e.kind == AccessKind::Free) {
                    if free.is_some() {
                        many = true;
                    }
                    free = Some(u.op);
                }
            }
            let Some(free) = free.filter(|_| !many) else { continue };
            let Some(block) = ssa.op(a).parent_block() else { continue };
            if ssa.op(free).parent_block() != Some(block) {
                continue;
            }
            let aliases = BufferAliases::new(ssa, &self.behaviors, cx.ctx()).aliases(res);
            let mut last: Option<OpId> = None;
            for v in aliases {
                for u in ssa.value(v).uses() {
                    if u.op == free {
                        continue;
                    }
                    let Some(top) = ancestor_in(ssa, block, u.op) else { continue };
                    if last.is_none_or(|l| happens_before(ssa, l, top)) {
                        last = Some(top);
                    }
                }
            }
            let Some(last) = last else { continue };
            ssa.op_mut(free).move_to(At::After(last));
        }
    }
}

/// `op` 在块 `b` 里的祖先（含自身）
fn ancestor_in(ssa: &StaticSingleAssignment<'_>, b: BlockId, op: OpId) -> Option<OpId> {
    let mut o = op;
    loop {
        if ssa.op(o).parent_block() == Some(b) {
            return Some(o);
        }
        o = ssa.op(o).parent_op()?;
    }
}

fn before_in_block(ssa: &StaticSingleAssignment<'_>, a: OpId, b: OpId) -> bool {
    let Some(blk) = ssa.op(a).parent_block() else { return false };
    for o in ssa.block(blk).ops() {
        if o == a {
            return true;
        }
        if o == b {
            return false;
        }
    }
    false
}

/// `a` 在 `b` 之前执行（上游 `happensBefore`）：`a` 是 `b` 的祖先时不算
fn happens_before(ssa: &StaticSingleAssignment<'_>, a: OpId, b: OpId) -> bool {
    let mut a = a;
    loop {
        if ssa.op(b).ancestors().any(|p| p == a) {
            return false;
        }
        if let Some(blk) = ssa.op(a).parent_block()
            && let Some(anc) = ancestor_in(ssa, blk, b)
        {
            return before_in_block(ssa, a, anc);
        }
        let Some(p) = ssa.op(a).parent_op() else { return false };
        a = p;
    }
}
