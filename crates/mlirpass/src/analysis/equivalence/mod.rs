//! 结构等价：
//! - [`RegionEquivalence`]：两个 region 逐块逐 op 相同（值、块按位置对应）；
//! - [`ops_equivalent`]、[`BlockNumbering`]：两个 op 除操作数的值以外相同、值在块里的序号（合并相同块用）。

use alloc::vec::Vec;

use mlircontext::{BlockId, Context, IdMap, OpId, Part, RegionId, Traits, ValueId};
use mlircontext::{Def, StaticSingleAssignment};

/// 结构等价的比较，记着左右值、块的对应
pub(crate) struct RegionEquivalence<'r, 'a> {
    ctx: &'r Context,
    ssa: &'r StaticSingleAssignment<'a>,
    values: IdMap<ValueId, ValueId>,
    blocks: IdMap<BlockId, BlockId>,
}

impl<'r, 'a> RegionEquivalence<'r, 'a> {
    pub(crate) fn new(ctx: &'r Context, ssa: &'r StaticSingleAssignment<'a>) -> Self {
        Self { ctx, ssa, values: IdMap::default(), blocks: IdMap::default() }
    }

    pub(crate) fn regions(&mut self, l: RegionId, r: RegionId) -> bool {
        let (lb, rb) = (self.ssa.region(l).blocks().to_vec(), self.ssa.region(r).blocks().to_vec());
        if lb.len() != rb.len() {
            return false;
        }
        // 先对上块与块参数（后继可能指向后面的块）
        for (&x, &y) in lb.iter().zip(&rb) {
            let (xa, ya) = (self.ssa.block(x).args(), self.ssa.block(y).args());
            if xa.len() != ya.len() || xa.iter().zip(ya).any(|(&p, &q)| self.ssa.value(p).ty() != self.ssa.value(q).ty()) {
                return false;
            }
            self.blocks.insert(x, y);
            for (&p, &q) in xa.iter().zip(ya) {
                self.values.insert(p, q);
            }
        }
        for (&x, &y) in lb.iter().zip(&rb) {
            let (xo, yo): (Vec<OpId>, Vec<OpId>) = (self.ssa.block(x).ops().collect(), self.ssa.block(y).ops().collect());
            if xo.len() != yo.len() || !xo.iter().zip(&yo).all(|(&p, &q)| self.ops(p, q)) {
                return false;
            }
        }
        true
    }

    fn ops(&mut self, l: OpId, r: OpId) -> bool {
        let (a, b) = (self.ssa.op(l).data(), self.ssa.op(r).data());
        if a.name() != b.name() || !a.same_attrs(b) {
            return false;
        }
        let (lr, rr) = (self.ssa.op(l).results(), self.ssa.op(r).results());
        if lr.len() != rr.len() || lr.iter().zip(rr).any(|(&p, &q)| self.ssa.value(p).ty() != self.ssa.value(q).ty()) {
            return false;
        }
        let (lo, ro) = (self.ssa.op(l).operands(), self.ssa.op(r).operands());
        if lo.len() != ro.len() {
            return false;
        }
        let mut mapped: Vec<ValueId> = lo.iter().map(|v| self.values.get(v).copied().unwrap_or(*v)).collect();
        let mut rhs: Vec<ValueId> = ro.to_vec();
        if self.ctx.has_trait(a, Traits::IS_COMMUTATIVE) {
            mapped.sort();
            rhs.sort();
        }
        if mapped != rhs {
            return false;
        }
        let (ls, rs) = (self.ssa.op(l).successors(), self.ssa.op(r).successors());
        if ls.len() != rs.len() || ls.iter().zip(rs).any(|(p, q)| self.blocks.get(p) != Some(q)) {
            return false;
        }
        let (lg, rg) = (self.ssa.op(l).regions().to_vec(), self.ssa.op(r).regions().to_vec());
        if lg.len() != rg.len() || !lg.iter().zip(&rg).all(|(&p, &q)| self.regions(p, q)) {
            return false;
        }
        for (&p, &q) in lr.iter().zip(rr) {
            self.values.insert(p, q);
        }
        true
    }
}

/// 比较两块是否相同所需的数据（MLIR 的 `BlockEquivalenceData`）
pub(crate) struct BlockNumbering {
    pub(crate) block: BlockId,
    /// 有结果的 op → 它第一个结果的序号（块参数在前）
    pub(crate) order: IdMap<OpId, usize>,
}

impl BlockNumbering {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, block: BlockId) -> Self {
        let mut at = ssa.block(block).args().len();
        let mut order = IdMap::default();
        for o in ssa.block(block).ops() {
            let d = ssa.op(o).data();
            let n = d.results().len();
            if n > 0 {
                order.insert(o, at);
                at += n;
            }
        }
        Self { block, order }
    }

    pub(crate) fn order_of(&self, ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<usize> {
        match ssa.value(v).def() {
            Def::Arg(_, i) => Some(i as usize),
            Def::Result(o, k) => Some(self.order.get(&o)? + k as usize),
            Def::Forward(_) => None,
        }
    }
}

/// 不看操作数的值，两个 op 等价（MLIR `OperationEquivalence::isEquivalentTo` 配 `ignoreValueEquivalence`、
/// 忽略位置）
pub(crate) fn ops_equivalent(ssa: &StaticSingleAssignment<'_>, l: OpId, r: OpId) -> bool {
    let (a, b) = (ssa.op(l).data(), ssa.op(r).data());
    let parts = [Part::Operands, Part::Results, Part::Successors, Part::Regions];
    if a.name() != b.name()
        || a.attrs() != b.attrs()
        || a.props() != b.props()
        || parts.iter().any(|&p| a.group_sizes(p) != b.group_sizes(p))
        || a.operands().len() != b.operands().len()
        || a.results().len() != b.results().len()
        || a.successors().len() != b.successors().len()
        || a.regions().len() != b.regions().len()
    {
        return false;
    }
    if a.operands().iter().zip(b.operands()).any(|(&x, &y)| x != y && ssa.value(x).ty() != ssa.value(y).ty()) {
        return false;
    }
    a.results().iter().zip(b.results()).all(|(&x, &y)| ssa.value(x).ty() == ssa.value(y).ty())
}
