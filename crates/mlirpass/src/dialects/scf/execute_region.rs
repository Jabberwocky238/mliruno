//! `scf.execute_region`: its canonicalization pattern (upstream `SCF.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId};
use mlirformat::scf;

use super::_canonicalize::*;
use crate::region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::ExecuteRegion<'a> {
    type Patterns = (MultiBlockExecuteInliner, (MakeRegionBranchOpSuccessorInputsDead<scf::ExecuteRegion<'a>>, (RemoveDuplicateSuccessorInputUses<scf::ExecuteRegion<'a>>, (RemoveDeadRegionBranchOpSuccessorInputs<scf::ExecuteRegion<'a>>, (InlineRegionBranchOp<scf::ExecuteRegion<'a>>, ())))));
}

// TODO: RegionBranchOpInterfacePatterns and InlineRegionBranchOp need RegionBranchOpInterface, not in
// mlirformat yet

/// `MultiBlockExecuteInliner` (upstream's canonicalization pattern of the name)
pub struct MultiBlockExecuteInliner;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for MultiBlockExecuteInliner {
    const NAME: &'static str = "MultiBlockExecuteInliner";

    fn matches(op: &O) -> bool {
        Contains::<scf::ExecuteRegion<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.get::<scf::ExecuteRegion<'a>>(op).is_none_or(|e| e.no_inline) {
            return false;
        }
        // its parent a function (FunctionOpInterface: a symbol op whose region is not a graph) or
        // another scf.execute_region
        let Some(parent) = b.parent_op(op) else { return false };
        let is_func = b.spec(parent).traits.set.is_isolated_from_above && b.spec(parent).traits.set.automatic_allocation_scope;
        if !(is_func || b.is::<scf::ExecuteRegion<'a>>(parent)) {
            return false;
        }
        let region = b.region(op, 0);
        let entry_blk = b.blocks(region)[0];
        let blocks = b.blocks(region).to_vec();
        let Some(prev) = b.parent_block(op) else { return false };
        let post = rw.split_block(op);
        rw.set_end(prev);
        let parts = mlirformat::cf::BrParts { dest: entry_blk, dest_operands: Vec::new(), dest_types: Vec::new() };
        rw.create(mlirformat::cf::Br::default(), mlirformat::cf::Br::state(parts, Vec::new(), None));
        for blk in blocks {
            let Some(t) = rw.ssa().last_op(blk) else { continue };
            if rw.ssa().is::<scf::YieldOp<'a>>(t) {
                let vals = rw.ssa().operands(t).to_vec();
                let parts = mlirformat::cf::BrParts { dest: post, dest_types: types(rw.ssa(), &vals), dest_operands: vals };
                rw.replace_with(t, mlirformat::cf::Br::default(), mlirformat::cf::Br::state(parts, Vec::new(), None));
            }
        }
        let outer = rw.ssa().block_parent(prev).expect("in a region");
        let at = rw.ssa().blocks(outer).iter().position(|x| *x == post).expect("the block split off");
        rw.inline_region(region, outer, at);
        let results = rw.ssa().results(op).to_vec();
        let args: Vec<ValueId> = results.iter().map(|r| {
            let ty = rw.ssa().value_type(*r).clone();
            rw.modify(op, |s| s.add_arg(post, ty, None))
        }).collect();
        rw.replace_op(op, &args);
        true
    }
}
