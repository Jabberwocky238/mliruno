//! 穿过一个块而不在里面用到的值有几个 [`live_through`]

use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, OpId, RegionId, Ty, TypeData, ValueId};
use mlircontext::StaticSingleAssignment;

/// 每个块里穿过而不用的虚拟寄存器各类的个数（块进口活跃、块内没有使用）：占着寄存器，算进压力的底数
pub(crate) fn live_through(ssa: &StaticSingleAssignment<'_>, region: RegionId, class: impl Fn(Ty) -> Option<usize>) -> IdMap<BlockId, [usize; 2]> {
    let mut count: IdMap<BlockId, [usize; 2]> = IdMap::default();
    let block_of = |o: OpId| ssa.op(o).parent_block();
    for &b in ssa.region(region).blocks() {
        let defs = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().iter().copied()));
        for v in defs.collect::<Vec<ValueId>>() {
            let Some(c) = class(ssa.value(v).ty()) else { continue };
            let used: IdSet<BlockId> = ssa.value(v).uses().iter().filter_map(|u| block_of(u.op)).collect();
            // 从使用的块往前驱回溯到定义块：途经的块进口都活跃
            let mut seen: IdSet<BlockId> = IdSet::default();
            let mut work: Vec<BlockId> = used.iter().copied().filter(|&u| u != b).collect();
            while let Some(x) = work.pop() {
                if x == b || !seen.insert(x) {
                    continue;
                }
                if !used.contains(&x) {
                    count.entry(x).or_default()[c] += 1;
                }
                work.extend(ssa.block(x).preds().iter().filter_map(|u| block_of(u.op)));
            }
        }
    }
    count
}
