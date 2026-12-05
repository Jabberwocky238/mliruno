//! `cf.br`: its canonicalization pattern (upstream `BranchOp::getCanonicalizationPatterns`)

use mlircontext::{Contains, OpId};
use mlirformat::cf;

use super::_canonicalize::{br, collapse_branch, parent, succ_operands, uniform_block_args, CfRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: CfRegistry<'a>> Canonicalize<'a, O> for cf::Br<'a> {
    type Patterns = (BranchCanonicalize, ());
}

/// A branch to the only successor of a block merges the blocks, one to a block that only branches
/// on goes where it goes; the uniform arguments of its destination fold
pub struct BranchCanonicalize;

impl<'a, O: CfRegistry<'a>> Pattern<'a, O> for BranchCanonicalize {
    const NAME: &'static str = "BranchCanonicalize";

    fn matches(op: &O) -> bool {
        Contains::<cf::Br<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let succ = b.successors(op)[0];
        let current = parent(b, op);
        let operands = succ_operands(b, op, 0);
        if succ != current && b.preds(succ).len() == 1 {
            rw.erase_op(op);
            rw.merge_blocks(succ, current, &operands);
            return true;
        }
        if succ == current {
            return false;
        }
        if let Some((dest, fwd)) = collapse_branch(b, succ, &operands) {
            return br(rw, op, dest, &fwd);
        }
        uniform_block_args(rw, succ)
    }
}
