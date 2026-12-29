//! 单个值的活跃块 [`LiveBlocks`]

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{BlockId, ValueId};
use mlircontext::StaticSingleAssignment;

/// 值活进、活出哪些块
#[derive(Default)]
pub(crate) struct LiveBlocks {
    pub(crate) into: BTreeSet<BlockId>,
    pub(crate) out: BTreeSet<BlockId>,
}

impl LiveBlocks {
    /// 从各用处沿前驱往回走到定义所在的块
    pub(crate) fn of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Self {
        let home = match ssa.value(v).def() {
            mlircontext::Def::Result(o, _) => ssa.op(o).parent_block(),
            mlircontext::Def::Arg(b, _) => Some(b),
            mlircontext::Def::Forward(_) => None,
        };
        let mut live = Self::default();
        let mut work: Vec<BlockId> = ssa.value(v).uses().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect();
        while let Some(b) = work.pop() {
            if Some(b) == home || !live.into.insert(b) {
                continue;
            }
            for p in ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()) {
                live.out.insert(p);
                work.push(p);
            }
        }
        live
    }
}
