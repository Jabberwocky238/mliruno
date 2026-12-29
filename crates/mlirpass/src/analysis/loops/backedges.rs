//! 块间回边 [`Backedges`]：结构化控制流之外还有没有环

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId};
use mlircontext::StaticSingleAssignment;

/// 块间回边（上游 `Backedges`）
pub(crate) struct Backedges<'s, 'a> {
    ssa: &'s StaticSingleAssignment<'a>,
    visited: BTreeSet<BlockId>,
    edges: BTreeSet<(BlockId, BlockId)>,
}

impl<'s, 'a> Backedges<'s, 'a> {
    pub(crate) fn count(ssa: &'s StaticSingleAssignment<'a>, op: OpId) -> usize {
        let mut b = Self { ssa, visited: BTreeSet::new(), edges: BTreeSet::new() };
        b.op(op);
        b.edges.len()
    }

    fn op(&mut self, o: OpId) {
        let cur = self.ssa.op(o).parent_block().unwrap_or_else(|| self.ssa.cfg().top());
        for &s in self.ssa.op(o).successors() {
            self.block(s, cur);
        }
        for &r in self.ssa.op(o).regions() {
            if let Some(&e) = self.ssa.region(r).blocks().first() {
                self.block(e, cur);
            }
        }
    }

    fn block(&mut self, b: BlockId, pred: BlockId) {
        if !self.visited.insert(b) {
            self.edges.insert((pred, b));
            return;
        }
        for o in self.ssa.block(b).ops().collect::<Vec<_>>() {
            self.op(o);
        }
        self.visited.remove(&b);
    }
}
