//! `memref.alloca_scope` 的规范化规则（MLIR `MemRefOps.cpp` 的 `AllocaScopeInliner`、`AllocaScopeHoister`）：
//!
//! - 体内没有（可能的）自动分配时把体内联到外面；有的话要求外层 op 本身是自动分配作用域、且本 op 是块里终结符前的
//!   最后一个 op，内联后分配仍在同一作用域结束。
//! - 体内与外层作用域之间隔着不是作用域的 op（都是各自块里终结符前的最后一个 op）时，把不依赖这些 op 内部值的
//!   `alloca` 提到最外那个非作用域 op 之前。

use crate::behaviors::MemEffects;
use alloc::vec::Vec;

use mlircontext::{OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::{llvm, memref};
use mlircontext::{At, Mapping};

use super::{RuleRewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AllocaScopeInliner);
    t.add(AllocaScopeHoister);
}

/// 自动分配作用域相关的查询
struct AutoAlloc<'r, 's, 'a> {
    rw: &'r RuleRewriter<'s, 'a>,
}

impl AutoAlloc<'_, '_, '_> {
    fn has(&self, op: OpId, t: &str) -> bool {
        self.rw.ctx().has_trait(self.rw.ssa().op(op).data(), t)
    }

    /// 一定是自动分配（结果在所在作用域结束时释放）：`memref.alloca` / `llvm.alloca`
    fn guaranteed(&self, op: OpId) -> bool {
        let o = self.rw.ssa().op(op);
        o.is::<memref::AllocaOp>() || o.is::<llvm::AllocaOp>()
    }

    /// 本身可能是自动分配：副作用不知道（且不是递归副作用的 op）或就是自动分配（上游 `isOpItselfPotentialAutomaticAllocation`）
    fn potential(&self, op: OpId) -> bool {
        if self.has(op, Traits::HAS_RECURSIVE_MEMORY_EFFECTS) {
            return false;
        }
        self.guaranteed(op) || self.rw.dialects().effects(self.rw.ctx(), self.rw.ssa(), op).is_none()
    }

    /// `op` 内部（不含自身、不进嵌套的作用域）有可能的自动分配
    fn inside(&self, op: OpId) -> bool {
        let ssa = self.rw.ssa();
        let mut work: Vec<OpId> = Vec::new();
        let push_children = |o: OpId, work: &mut Vec<OpId>| {
            for &r in ssa.op(o).regions() {
                for &b in ssa.region(r).blocks() {
                    work.extend(ssa.block(b).ops());
                }
            }
        };
        push_children(op, &mut work);
        while let Some(o) = work.pop() {
            if self.potential(o) {
                return true;
            }
            if !self.has(o, Traits::AUTOMATIC_ALLOCATION_SCOPE) {
                push_children(o, &mut work);
            }
        }
        false
    }

    /// 块里终结符前的最后一个 op，且所在 region 只有一个块（上游 `lastNonTerminatorInRegion`）
    fn last_non_terminator(&self, op: OpId) -> bool {
        let ssa = self.rw.ssa();
        let Some(next) = ssa.op(op).next() else { return false };
        let one_block = ssa.op(op).parent_block().and_then(|b| ssa.block(b).parent()).is_some_and(|r| ssa.region(r).blocks().len() == 1);
        ssa.op(next).next().is_none() && self.has(next, Traits::IS_TERMINATOR) && one_block
    }

    /// 值定义在 region `r` 里（任意深度）
    fn defined_in(&self, v: ValueId, r: RegionId) -> bool {
        let ssa = self.rw.ssa();
        let mut b = ssa.value(v).block();
        while let Some(x) = b {
            if ssa.block(x).parent() == Some(r) {
                return true;
            }
            b = ssa.block(x).parent_op().and_then(|p| ssa.op(p).parent_block());
        }
        false
    }
}

struct AllocaScopeInliner;

impl<'a> Rule<'a> for AllocaScopeInliner {
    type Root = memref::AllocaScopeOp;

    fn rewrite(&self, r: &memref::AllocaScopeOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        {
            let q = AutoAlloc { rw };
            if q.inside(op) {
                let parent_scope = rw.ssa().op(op).parent_op().is_some_and(|p| q.has(p, Traits::AUTOMATIC_ALLOCATION_SCOPE));
                if !parent_scope || !q.last_non_terminator(op) {
                    return false;
                }
            }
        }
        let Some(&body) = rw.ssa().region(r.body_region).blocks().first() else { return false };
        let Some(term) = rw.ssa().block(body).last_op() else { return false };
        let results = rw.ssa().op(term).operands().to_vec();
        rw.inline_block_before(body, op, &[]);
        rw.replace(op, &results);
        rw.erase(term);
        true
    }
}

struct AllocaScopeHoister;

impl<'a> Rule<'a> for AllocaScopeHoister {
    type Root = memref::AllocaScopeOp;

    fn rewrite(&self, _: &memref::AllocaScopeOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let (target, to_hoist) = {
            let q = AutoAlloc { rw };
            let ssa = rw.ssa();
            if !ssa.op(op).ancestors().any(|p| q.has(p, Traits::AUTOMATIC_ALLOCATION_SCOPE)) {
                return false;
            }
            let Some(mut last) = ssa.op(op).parent_op() else { return false };
            if q.has(last, Traits::AUTOMATIC_ALLOCATION_SCOPE) || !q.last_non_terminator(op) || !q.last_non_terminator(last) {
                return false;
            }
            loop {
                let Some(p) = ssa.op(last).parent_op() else { return false };
                if q.has(p, Traits::AUTOMATIC_ALLOCATION_SCOPE) {
                    break;
                }
                last = p;
                if !q.last_non_terminator(last) {
                    return false;
                }
            }
            // `last` 里包住本 op 的 region
            let Some(containing) = ssa.op(last).regions().iter().copied().find(|&r| core::iter::once(op).chain(ssa.op(op).ancestors()).any(|o| ssa.op(o).parent_block().and_then(|b| ssa.block(b).parent()) == Some(r)))
            else {
                return false;
            };
            let hoist: Vec<OpId> = ssa.op(op).postorder().into_iter().filter(|&o| q.guaranteed(o) && !ssa.op(o).operands().iter().any(|&v| q.defined_in(v, containing))).collect();
            (last, hoist)
        };
        if to_hoist.is_empty() {
            return false;
        }
        for o in to_hoist {
            let mut map = Mapping::default();
            let c = rw.clone(o, &mut map, At::Before(target));
            let vs = rw.ssa().op(c).results().to_vec();
            rw.replace(o, &vs);
        }
        true
    }
}
