//! 块从所在 region 的入口走不走得到 [`Reachable`]：只看控制流，不看条件；按 region 缓存。要看常量条件的见
//! [`Reach`](super::Reach)。

use mlircontext::{BlockId, OpId, RegionId};
use mlircontext::StaticSingleAssignment;

/// 各 region 里从入口块走得到的块（按 region 算一次、记下）
#[derive(Default)]
pub(crate) struct Reachable {
    done: alloc::collections::BTreeSet<RegionId>,
    blocks: alloc::collections::BTreeSet<BlockId>,
}

impl Reachable {
    /// `op` 所在的块走得到
    pub(crate) fn has(&mut self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        let Some(blk) = ssa.op(op).parent_block() else { return true };
        let Some(r) = ssa.block(blk).parent() else { return true };
        if self.done.insert(r)
            && let Some(&entry) = ssa.region(r).blocks().first()
        {
            let mut work = alloc::vec![entry];
            self.blocks.insert(entry);
            while let Some(b) = work.pop() {
                let Some(t) = ssa.block(b).last_op() else { continue };
                for &s in ssa.op(t).successors() {
                    if self.blocks.insert(s) {
                        work.push(s);
                    }
                }
            }
        }
        self.blocks.contains(&blk)
    }
}
