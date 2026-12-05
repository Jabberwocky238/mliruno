//! upstream's `Liveness` (`mlir/lib/Analysis/Liveness.cpp`): the values live into and out of each
//! block in an op, a value used inside a nested op counting as a use in the block holding it

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use mlircontext::{BlockId, Def, OpId, RegionId, ValueId, SSA};

/// The live-in and live-out values of the blocks of an op
pub(super) struct Liveness {
    live_in: BTreeMap<BlockId, BTreeSet<ValueId>>,
    live_out: BTreeMap<BlockId, BTreeSet<ValueId>>,
}

/// upstream's `BlockInfoBuilder`
struct Info {
    defs: BTreeSet<ValueId>,
    uses: BTreeSet<ValueId>,
    ins: BTreeSet<ValueId>,
    outs: BTreeSet<ValueId>,
}

/// The block of `region` that holds `op` (itself or an ancestor of it)
fn ancestor_block<O: mlircontext::Registry>(ssa: &SSA<'_, O>, region: RegionId, op: OpId) -> Option<BlockId> {
    let mut at = op;
    loop {
        let b = ssa.parent_block(at)?;
        if ssa.block_parent(b) == Some(region) {
            return Some(b);
        }
        at = ssa.region_parent(ssa.block_parent(b)?)?;
    }
}

/// The successors of `block` (its terminator's)
fn successors<O: mlircontext::Registry>(ssa: &SSA<'_, O>, block: BlockId) -> Vec<BlockId> {
    ssa.last_op(block).map(|t| ssa.successors(t).to_vec()).unwrap_or_default()
}

impl Info {
    fn new<O: mlircontext::Registry>(ssa: &SSA<'_, O>, block: BlockId) -> Self {
        let mut info = Info { defs: BTreeSet::new(), uses: BTreeSet::new(), ins: BTreeSet::new(), outs: BTreeSet::new() };
        let Some(region) = ssa.block_parent(block) else { return info };
        let gather_out = |info: &mut Info, v: ValueId| {
            if ssa.uses(v).iter().any(|u| ancestor_block(ssa, region, u.op).is_some_and(|b| b != block)) {
                info.outs.insert(v);
            }
        };
        for a in ssa.args(block) {
            info.defs.insert(*a);
            gather_out(&mut info, *a);
        }
        for op in ssa.block_ops(block) {
            for r in ssa.results(op) {
                gather_out(&mut info, *r);
            }
        }
        for top in ssa.block_ops(block) {
            for o in ssa.preorder(top) {
                info.defs.extend(ssa.results(o).iter().copied());
                info.uses.extend(ssa.operands(o).iter().copied());
                for r in ssa.regions(o) {
                    for b in ssa.blocks(*r) {
                        info.defs.extend(ssa.args(*b).iter().copied());
                    }
                }
            }
        }
        let defs = info.defs.clone();
        info.uses.retain(|v| !defs.contains(v));
        info
    }

    fn update_in(&mut self) -> bool {
        let new: BTreeSet<ValueId> = self.uses.union(&self.outs).filter(|v| !self.defs.contains(v)).copied().collect();
        if new.len() == self.ins.len() {
            return false;
        }
        self.ins = new;
        true
    }
}

impl Liveness {
    pub(super) fn new<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Self {
        let mut infos: BTreeMap<BlockId, Info> = BTreeMap::new();
        let mut work: Vec<BlockId> = Vec::new();
        let preds = |b: BlockId| -> Vec<BlockId> { ssa.preds(b).iter().filter_map(|u| ssa.parent_block(u.op)).collect() };
        for o in ssa.preorder(op) {
            for r in ssa.regions(o) {
                for b in ssa.blocks(*r) {
                    let mut info = Info::new(ssa, *b);
                    if info.update_in() {
                        work.extend(preds(*b));
                    }
                    infos.insert(*b, info);
                }
            }
        }
        while let Some(b) = work.pop() {
            let succ_ins: Vec<ValueId> = successors(ssa, b).iter().filter_map(|s| infos.get(s)).flat_map(|i| i.ins.iter().copied()).collect();
            let Some(info) = infos.get_mut(&b) else { continue };
            info.outs.extend(succ_ins);
            if info.update_in() {
                work.extend(preds(b));
            }
        }
        let mut live_in = BTreeMap::new();
        let mut live_out = BTreeMap::new();
        for (b, i) in infos {
            live_in.insert(b, i.ins);
            live_out.insert(b, i.outs);
        }
        Liveness { live_in, live_out }
    }

    pub(super) fn live_in(&self, b: BlockId) -> impl Iterator<Item = ValueId> + '_ {
        self.live_in.get(&b).into_iter().flatten().copied()
    }

    pub(super) fn live_out(&self, b: BlockId) -> impl Iterator<Item = ValueId> + '_ {
        self.live_out.get(&b).into_iter().flatten().copied()
    }
}

/// The block a value is defined in
pub(super) fn value_block<O: mlircontext::Registry>(ssa: &SSA<'_, O>, v: ValueId) -> Option<BlockId> {
    match ssa.def(v) {
        Def::Result(op, _) => ssa.parent_block(op),
        Def::Arg(b, _) => Some(b),
        Def::Forward => None,
    }
}
