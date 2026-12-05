//! `control-flow-sink` (upstream `ControlFlowSink.cpp`, `ControlFlowSinkUtils.cpp`): the
//! memory effect free ops whose every user is in a region a region branch op runs at most once
//! move to the start of that region, the ops they use after them

use alloc::vec::Vec;
use mlircontext::{At, Error, OpId, RegionId, SSA};
use mlirformat::RegionBranchOpInterfaceOps;
use moremath::Executor;

use crate::analysis::{is_memory_effect_free, Dominance};
use crate::pass::{Options, Pass};
use crate::rewrite::{operand_constants, Rewriter, Rewrites};

/// `control-flow-sink`
pub struct ControlFlowSink;

impl<'a, O: mlirformat::Registry<'a> + Rewrites<'a> + RegionBranchOpInterfaceOps<'a>, X: Executor + Sync> Pass<'a, O, X> for ControlFlowSink {
    const NAME: &'static str = "control-flow-sink";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        // sinking moves ops, never blocks
        let dom = Dominance::new(ssa, op);
        let branches: Vec<OpId> = ssa.postorder(op);
        for b in branches {
            let regions = singly_executed(ssa, b);
            let mut rw = Rewriter::new(ssa);
            for r in regions {
                if !rw.ssa().blocks(r).is_empty() {
                    sink_region(&mut rw, &dom, r);
                }
            }
        }
        Ok(())
    }
}

/// The regions of region branch op `branch` that run at most once, given the constant values of
/// its operands (`getSinglyExecutedRegionsToSink`); none where it is no region branch op
fn singly_executed<'a, O: mlirformat::Registry<'a> + Rewrites<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &mut SSA<'a, O>, branch: OpId) -> Vec<RegionId> {
    if ssa.regions(branch).is_empty() {
        return Vec::new();
    }
    let operands = operand_constants(ssa, branch);
    let Some(bounds) = mlirformat::region_invocation_bounds(ssa, branch, &operands) else { return Vec::new() };
    ssa.regions(branch).iter().zip(bounds).filter(|(_, b)| b.upper.is_some_and(|u| u <= 1)).map(|(r, _)| *r).collect()
}

/// Whether the entry of `region` dominates the block of every user of `op` (`allUsersDominatedBy`)
fn users_dominated<O: mlircontext::Registry>(ssa: &SSA<'_, O>, dom: &Dominance, op: OpId, region: RegionId) -> bool {
    let entry = ssa.blocks(region)[0];
    ssa.results(op).iter().flat_map(|r| ssa.uses(*r)).all(|u| ssa.parent_block(u.op).is_some_and(|b| dom.dominates_block(ssa, entry, b)))
}

/// Depth first from the ops of `region`: the memory effect free ops defining their operands
/// moved to its start once all their users are in it (`sinkRegion`, `tryToSinkPredecessors`)
fn sink_region<'a, O: mlirformat::Registry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dom: &Dominance, region: RegionId) {
    let mut stack: Vec<OpId> = rw.ssa().blocks(region).iter().flat_map(|b| rw.ssa().block_ops(*b)).collect();
    while let Some(user) = stack.pop() {
        for v in rw.ssa().operands(user).to_vec() {
            let ssa = rw.ssa();
            let Some(op) = ssa.defining_op(v) else { continue };
            if ssa.parent_block(op).and_then(|b| ssa.block_parent(b)) == Some(region) {
                continue;
            }
            if users_dominated(ssa, dom, op, region) && is_memory_effect_free(ssa, op) {
                let entry = ssa.blocks(region)[0];
                rw.move_op(op, At::Start(entry));
                stack.push(op);
            }
        }
    }
}
