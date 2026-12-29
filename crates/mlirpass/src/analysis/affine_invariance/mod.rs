//! 判断 op 在某个 `affine.for` 里是否不变（上游 `AffineLoopInvariantCodeMotion.cpp` 的 `isOpLoopInvariant` 等）。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, Traits, ValueId};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::affine;

use crate::behaviors::MemEffects;
use mlirformat::AccessKind;

pub(crate) struct AffineInvariance<'c, 's, 'a> {
    ctx: &'c Context,
    dialects: &'c mlirformat::Dialects,
    ssa: &'s StaticSingleAssignment<'a>,
    /// 被外提的循环
    lp: OpId,
    iv: ValueId,
    iter_args: Vec<ValueId>,
    /// 有使用者（或是仿射读写）的 op
    pub(crate) with_users: BTreeSet<OpId>,
    pub(crate) to_hoist: BTreeSet<OpId>,
}

impl<'c, 's, 'a> AffineInvariance<'c, 's, 'a> {
    pub(crate) fn new(ctx: &'c Context, dialects: &'c mlirformat::Dialects, ssa: &'s StaticSingleAssignment<'a>, lp: OpId, body: RegionId) -> Self {
        let args = ssa.region(body).blocks().first().map(|&b| ssa.block(b).args().to_vec()).unwrap_or_default();
        let (iv, iter_args) = match args.split_first() {
            Some((&iv, rest)) => (iv, rest.to_vec()),
            None => (ValueId::default(), Vec::new()),
        };
        Self { ctx, dialects, ssa, lp, iv, iter_args, with_users: BTreeSet::new(), to_hoist: BTreeSet::new() }
    }

    /// 仿射读写 op 的 memref（上游 `AffineReadOpInterface` / `AffineWriteOpInterface`）：（memref，是否写）
    fn affine_access(&self, o: OpId) -> Option<(ValueId, bool)> {
        let op = self.ssa.op(o);
        if let Some(x) = op.get::<affine::LoadOp>() {
            return Some((x.memref, false));
        }
        if let Some(x) = op.get::<affine::VectorLoadOp>() {
            return Some((x.memref, false));
        }
        if let Some(x) = op.get::<affine::StoreOp>() {
            return Some((x.memref, true));
        }
        op.get::<affine::VectorStoreOp>().map(|x| (x.memref, true))
    }

    /// 上游 `hasEffect<E>(op, value)`：op 自己（不含 region 里的）对 `value` 有这种副作用
    fn has_effect(&self, o: OpId, value: ValueId, kind: AccessKind) -> bool {
        if self.ctx.has_trait(self.ssa.op(o).data(), Traits::HAS_RECURSIVE_MEMORY_EFFECTS) {
            return false;
        }
        self.dialects.effects(self.ctx, self.ssa, o).is_some_and(|es| es.iter().any(|e| e.kind == kind && e.addr == Some(value)))
    }

    /// 上游 `isOpLoopInvariant`
    pub(crate) fn op_invariant(&mut self, o: OpId) -> bool {
        let ssa = self.ssa;
        let op = ssa.op(o);
        if let Some(x) = op.get::<affine::IfOp>() {
            if !self.region_invariant(x.then_region) || !self.region_invariant(x.else_region) {
                return false;
            }
        } else if let Some(x) = op.get::<affine::ForOp>() {
            if !self.region_invariant(x.region) {
                return false;
            }
        } else if let Some(x) = op.get::<affine::ParallelOp>() {
            if !self.region_invariant(x.region) {
                return false;
            }
        } else if let Some((memref, write)) = self.affine_access(o) {
            self.with_users.insert(o);
            for u in ssa.value(memref).uses() {
                let user = u.op;
                if user == o {
                    continue;
                }
                if (self.has_effect(user, memref, AccessKind::Write) || (self.has_effect(user, memref, AccessKind::Read) && write))
                    && ssa.op(user).ancestors().any(|a| a == self.lp)
                {
                    return false;
                }
            }
        } else if !self.dialects.is_free(self.ctx, ssa, o) {
            return false;
        }
        for &v in op.operands() {
            if v == self.iv || self.iter_args.contains(&v) {
                return false;
            }
            if let Some(d) = ssa.value(v).defining_op()
                && self.with_users.contains(&d)
                && !self.to_hoist.contains(&d)
            {
                return false;
            }
        }
        self.to_hoist.insert(o);
        true
    }

    /// 上游 `areAllOpsInTheBlockListInvariant`
    fn region_invariant(&mut self, r: RegionId) -> bool {
        let ssa = self.ssa;
        ssa.region(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|o| self.op_invariant(o)))
    }
}
