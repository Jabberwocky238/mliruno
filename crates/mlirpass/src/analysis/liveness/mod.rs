//! 活跃性：
//! - [`BlockLiveness`]：整个函数，各块入口 / 出口活着的值；
//! - [`LiveBlocks`]：单个值活进、活出哪些块；
//! - [`live_through`]：穿过各块的值有几个（调度算寄存器压力用）。

mod through;
mod value;

pub(crate) use through::live_through;
pub(crate) use value::LiveBlocks;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, RegionId, ValueId};
use mlircontext::StaticSingleAssignment;

/// 块级活跃性（上游 `Liveness`）：值在块入口 / 出口是否活着；嵌套 region 里的使用算在外层块里
pub(crate) struct BlockLiveness {
    pub(crate) live_in: BTreeMap<BlockId, BTreeSet<ValueId>>,
    pub(crate) live_out: BTreeMap<BlockId, BTreeSet<ValueId>>,
}

impl BlockLiveness {
    pub(crate) fn new(ssa: &StaticSingleAssignment<'_>, root: OpId) -> Self {
        let blocks: Vec<BlockId> = ssa.op(root).preorder().flat_map(|o| ssa.op(o).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().copied()).collect::<Vec<_>>()).collect();
        let mut defs: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut uses: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut live_in: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        let mut live_out: BTreeMap<BlockId, BTreeSet<ValueId>> = BTreeMap::new();
        for &b in &blocks {
            let region = ssa.block(b).parent();
            let mut def: BTreeSet<ValueId> = ssa.block(b).args().iter().copied().collect();
            let mut used = BTreeSet::new();
            let mut out = BTreeSet::new();
            // 本块定义、在本 region 别的块里用到的值活出本块
            let top: Vec<ValueId> = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().to_vec())).collect();
            for v in top {
                let elsewhere = ssa.value(v).uses().iter().any(|u| Self::ancestor_block(ssa, u.op, region) != Some(b));
                if elsewhere {
                    out.insert(v);
                }
            }
            for o in ssa.block(b).ops() {
                for x in ssa.op(o).preorder() {
                    def.extend(ssa.op(x).results().iter().copied());
                    used.extend(ssa.op(x).operands().iter().copied());
                    for &r in ssa.op(x).regions() {
                        for &c in ssa.region(r).blocks() {
                            def.extend(ssa.block(c).args().iter().copied());
                        }
                    }
                }
            }
            let used: BTreeSet<ValueId> = used.difference(&def).copied().collect();
            defs.insert(b, def);
            uses.insert(b, used);
            live_out.insert(b, out);
            live_in.insert(b, BTreeSet::new());
        }
        let update_in = |b: BlockId, live_in: &mut BTreeMap<BlockId, BTreeSet<ValueId>>, live_out: &BTreeMap<BlockId, BTreeSet<ValueId>>| -> bool {
            let mut n: BTreeSet<ValueId> = uses[&b].union(&live_out[&b]).copied().collect();
            n.retain(|v| !defs[&b].contains(v));
            let changed = n.len() != live_in[&b].len();
            if changed {
                live_in.insert(b, n);
            }
            changed
        };
        let preds = |b: BlockId| -> Vec<BlockId> { ssa.block(b).preds().iter().filter_map(|u| ssa.op(u.op).parent_block()).collect() };
        let mut work: Vec<BlockId> = Vec::new();
        let push = |work: &mut Vec<BlockId>, ps: Vec<BlockId>| {
            for p in ps {
                if !work.contains(&p) {
                    work.push(p);
                }
            }
        };
        for &b in &blocks {
            if update_in(b, &mut live_in, &live_out) {
                push(&mut work, preds(b));
            }
        }
        while let Some(b) = work.pop() {
            let succs: Vec<BlockId> = ssa.block(b).last_op().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default();
            for s in succs {
                let add: Vec<ValueId> = live_in.get(&s).map(|x| x.iter().copied().collect()).unwrap_or_default();
                if let Some(out) = live_out.get_mut(&b) {
                    out.extend(add);
                }
            }
            if update_in(b, &mut live_in, &live_out) {
                push(&mut work, preds(b));
            }
        }
        Self { live_in, live_out }
    }

    /// `op` 在 `region` 里的祖先块
    fn ancestor_block(ssa: &StaticSingleAssignment<'_>, op: OpId, region: Option<RegionId>) -> Option<BlockId> {
        let mut x = op;
        loop {
            let b = ssa.op(x).parent_block()?;
            if ssa.block(b).parent() == region {
                return Some(b);
            }
            x = ssa.block(b).parent_op()?;
        }
    }
}
