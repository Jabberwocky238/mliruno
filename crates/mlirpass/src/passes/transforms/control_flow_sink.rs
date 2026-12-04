use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlirformat::interfaces::control_flow_interfaces::RegionBranchOpInterface;
use mlirformat::Error;

use crate::{BlockId, Body, BodyCx, DomTree, OpId, RegionId, Run};

/// ControlFlowSink (ControlFlowSink.cpp): the side-effect free ops of which every user is in a
/// region a region branch op runs at most once moved to the start of that region
/// (`controlFlowSink` of `getSinglyExecutedRegionsToSink`)
#[crate::pass("control-flow-sink")]
pub struct ControlFlowSink;

impl Run for ControlFlowSink {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut branches = Vec::new();
        body.walk_post(op, &mut |o| {
            if body.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(o).is_some() {
                branches.push(o);
            }
        });
        let mut sinker = Sinker { doms: BTreeMap::new() };
        for b in branches {
            for r in Self::singly_executed(body, b) {
                if !body[r].blocks.is_empty() {
                    sinker.sink_region(body, r);
                }
            }
        }
        Ok(())
    }
}

impl ControlFlowSink {
    /// `getSinglyExecutedRegionsToSink`: the regions of `branch` that run at most once, given
    /// the constant values of its operands
    fn singly_executed(body: &Body<'_>, branch: OpId) -> Vec<RegionId> {
        let Some(i) = body.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(branch) else { return Vec::new() };
        let operands: Vec<_> = body[branch].operands().iter().map(|v| body.def_op(*v).and_then(|d| body.constant_value(d))).collect();
        let bounds = i.get_region_invocation_bounds(body, branch, &operands);
        body[branch].regions().into_iter().zip(bounds).filter(|(_, b)| b.upper.is_some_and(|u| u <= 1)).map(|(r, _)| r).collect()
    }
}

/// `Sinker`, of the dominator trees of the regions it sank into
struct Sinker {
    doms: BTreeMap<RegionId, DomTree>,
}

impl Sinker {
    /// The block of `region` holding `block`, if `region` holds it
    fn ancestor_in(body: &Body<'_>, region: RegionId, mut block: BlockId) -> Option<BlockId> {
        loop {
            let r = body[block].parent?;
            if r == region {
                return Some(block);
            }
            block = body[body[r].parent].parent?;
        }
    }

    /// `allUsersDominatedBy`: whether the entry of `region` dominates the block of each user of
    /// `op`
    fn users_dominated(&mut self, body: &Body<'_>, op: OpId, region: RegionId) -> bool {
        let entry = body[region].blocks[0];
        let dom = self.doms.entry(region).or_insert_with(|| body.dom_tree(region));
        body[op].results.iter().flat_map(|r| body[*r].uses.iter()).all(|u| {
            body[u.op].parent.and_then(|blk| Self::ancestor_in(body, region, blk)).is_some_and(|a| dom.dominates(entry, a))
        })
    }

    /// `sinkRegion`: depth first from the ops of `region`, the side-effect free ops making their
    /// operands moved to its start once all their users are in it
    fn sink_region(&mut self, body: &mut Body<'_>, region: RegionId) {
        let mut stack: Vec<OpId> = body[region].blocks.clone().into_iter().flat_map(|b| body.block_ops(b)).collect();
        while let Some(user) = stack.pop() {
            for v in body[user].operands() {
                let Some(op) = body.def_op(v) else { continue };
                if body.op_region(op) == Some(region) {
                    continue;
                }
                if self.users_dominated(body, op, region) && body.is_memory_effect_free(op) {
                    let entry = body[region].blocks[0];
                    body.detach(op);
                    body.insert(op, entry, Some(0));
                    stack.push(op);
                }
            }
        }
    }
}
