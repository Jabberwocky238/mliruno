//! 哪些值活着 [`LiveValues`]（上游 `LivenessAnalysis`，`remove-dead-values` 用）：有副作用的 op、终结符要用到的值是活的，沿分支、
//! region 分支、调用往回传。可达性取 [`Reach`]。
//! 只看给定几个 region、不跨函数的是 [`RegionLive`]（区域化简用）。

mod region;

pub(crate) use region::RegionLive;

use alloc::borrow::Cow;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, IdSet, OpId, Traits, ValueId};
use mlirformat::dialects::func;
use mlircontext::StaticSingleAssignment;
use mlirformat::Dialects;

use super::Reach;
use crate::behaviors::MemEffects;
use crate::{Behaviors, BranchCx};

/// 活性分析
pub(crate) struct LiveValues<'s, 'a> {
    pub(crate) ctx: &'s Context,
    pub(crate) dialects: &'s Dialects,
    pub(crate) b: &'s Behaviors,
    pub(crate) ssa: &'s StaticSingleAssignment<'_>,
    pub(crate) reach: &'s Reach,
    pub(crate) live: IdSet<ValueId>,
}

impl<'s, 'a> LiveValues<'s, 'a> {
    pub(crate) fn is_live(&self, v: ValueId) -> bool {
        self.live.contains(&v)
    }

    fn mark(&mut self, v: ValueId) -> bool {
        self.live.insert(v)
    }

    fn any_live(&self, vs: &[ValueId]) -> bool {
        vs.iter().any(|&v| self.is_live(v))
    }

    /// op 不会被当作死代码删掉（有副作用，或是终结符）
    pub(crate) fn effectful(&self, op: OpId) -> bool {
        !self.dialects.would_be_trivially_dead(self.ctx, self.ssa, op)
    }

    pub(crate) fn in_live_block(&self, op: OpId) -> bool {
        self.ssa.op(op).parent_block().is_some_and(|b| self.reach.live.contains(&b))
    }

    pub(crate) fn cx(&self) -> BranchCx<'_, 'a> {
        BranchCx::new(self.ssa, &|_| None::<Cow<'_, Attr>>, false)
    }

    /// 不动点：活块里的 op 反复从后往前看，直到没有值再变活
    pub(crate) fn solve(&mut self, root: OpId) {
        let ops: Vec<OpId> = self.ssa.op(root).preorder().skip(1).filter(|&o| self.in_live_block(o)).collect();
        loop {
            let mut changed = false;
            for &o in ops.iter().rev() {
                changed |= self.visit(o);
            }
            if !changed {
                break;
            }
        }
    }

    fn mark_all(&mut self, vs: &[ValueId]) -> bool {
        let mut changed = false;
        for &v in vs {
            changed |= self.mark(v);
        }
        changed
    }

    /// 带后继的终结符：转发的操作数随块参数；不转发的是活的
    fn visit_branch(&mut self, o: OpId) -> bool {
        let ssa = self.ssa;
        let operands = ssa.op(o).operands().to_vec();
        if !self.b.branch().is_branch(ssa, o) {
            return self.mark_all(&operands);
        }
        let mut changed = false;
        let mut forwarded = 0;
        for (i, &dest) in ssa.op(o).successors().iter().enumerate() {
            let Some(vs) = self.b.branch().operands(ssa, o, i) else { return self.mark_all(&operands) };
            forwarded += vs.len();
            for (&a, &v) in ssa.block(dest).args().iter().zip(&vs) {
                if self.is_live(a) {
                    changed |= self.mark(v);
                }
            }
        }
        // 不转发的操作数在前面（条件、开关值）
        let fixed = operands.len().saturating_sub(forwarded);
        changed | self.mark_all(&operands[..fixed])
    }

    fn visit(&mut self, o: OpId) -> bool {
        let ssa = self.ssa;
        if !ssa.op(o).successors().is_empty() {
            return self.visit_branch(o);
        }
        let operands = ssa.op(o).operands().to_vec();
        // region 分支的终结符：转发的操作数在所属 op 处处理；不转发的看所属 op
        if let Some(parent) = ssa.op(o).parent_op()
            && self.b.region().is_terminator(ssa, o)
            && let Some(map) = self.b.region().operand_inputs(&self.cx(), parent)
        {
            let parent_needed = self.effectful(parent) || self.any_live(ssa.op(parent).results());
            let mut changed = false;
            for (k, &v) in operands.iter().enumerate() {
                if parent_needed && !map.iter().any(|((owner, i), _)| *owner == o && *i == k) {
                    changed |= self.mark(v);
                }
            }
            return changed;
        }
        // 函数的 return：调用点都已知时随各活调用点的结果，否则都是活的
        if ssa.op(o).is::<func::Return>()
            && let Some(f) = ssa.op(o).parent_op()
            && ssa.op(f).is::<func::FuncOp>()
        {
            if !self.reach.known.contains(&f) {
                return self.mark_all(&operands);
            }
            let mut changed = false;
            let callers: Vec<OpId> = self.reach.calls.iter().filter(|(c, callee)| **callee == f && self.in_live_block(**c)).map(|(c, _)| *c).collect();
            for c in callers {
                for (k, &r) in ssa.op(c).results().iter().enumerate() {
                    if self.is_live(r)
                        && let Some(&v) = operands.get(k)
                    {
                        changed |= self.mark(v);
                    }
                }
            }
            return changed;
        }
        if self.ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) {
            return self.mark_all(&operands);
        }
        // region 分支 op
        if let Some(map) = self.b.region().operand_inputs(&self.cx(), o) {
            let needed = self.effectful(o) || self.any_live(ssa.op(o).results());
            let mut changed = false;
            let mut inputs: IdSet<ValueId> = IdSet::default();
            for ((owner, k), to) in &map {
                inputs.extend(to.iter().copied());
                if self.any_live(to)
                    && let Some(&v) = ssa.op(*owner).operands().get(*k)
                {
                    changed |= self.mark(v);
                }
            }
            for (k, &v) in operands.iter().enumerate() {
                if needed && !map.iter().any(|((owner, i), _)| *owner == o && *i == k) {
                    changed |= self.mark(v);
                }
            }
            // 入口块里不是后继输入的参数（归纳变量）
            if needed {
                for &r in ssa.op(o).regions() {
                    if let Some(&entry) = ssa.region(r).blocks().first() {
                        for &a in ssa.block(entry).args() {
                            if !inputs.contains(&a) {
                                changed |= self.mark(a);
                            }
                        }
                    }
                }
            }
            return changed;
        }
        // 调用：实参随被调函数的入口块参数
        if ssa.op(o).is::<func::Call>() {
            let Some(&f) = self.reach.calls.get(&o) else { return self.mark_all(&operands) };
            let Some(&entry) = ssa.op(f).regions().first().and_then(|&r| ssa.region(r).blocks().first()) else { return self.mark_all(&operands) };
            let args = ssa.block(entry).args().to_vec();
            let mut changed = false;
            for (&a, &v) in args.iter().zip(&operands) {
                if self.is_live(a) {
                    changed |= self.mark(v);
                }
            }
            return changed;
        }
        if self.effectful(o) || self.any_live(ssa.op(o).results()) {
            return self.mark_all(&operands);
        }
        false
    }
}
