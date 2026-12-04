//! `acc.host_data`: its canonicalization pattern (upstream
//! `RemoveConstantIfConditionWithRegion`): a constant `if` condition; when false, the region runs
//! in place of the op

use mlircontext::{At, Contains, OpId};
use mlirformat::acc::HostDataOp;

use super::_canonicalize::{constant_if, drop_if, AccRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `RemoveConstantIfConditionWithRegionHostData`
pub struct RemoveConstantIfConditionWithRegionHostData;

impl<'a, O: AccRegistry<'a> + Contains<HostDataOp<'a>>> Pattern<'a, O> for RemoveConstantIfConditionWithRegionHostData {
    const NAME: &'static str = "RemoveConstantIfConditionWithRegionHostData";

    fn matches(op: &O) -> bool {
        Contains::<HostDataOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(c) = constant_if(rw.ssa(), op) else { return false };
        if c {
            drop_if(rw, op);
            return true;
        }
        let b = rw.ssa();
        let block = b.blocks(b.region(op, 0))[0];
        let Some(term) = b.last_op(block) else { return false };
        rw.inline_block(block, At::Before(op), &[]);
        let results = rw.ssa().operands(term).to_vec();
        rw.replace_op(op, &results);
        rw.erase_op(term);
        true
    }
}

impl<'a, O: AccRegistry<'a> + Contains<HostDataOp<'a>>> Canonicalize<'a, O> for HostDataOp<'a> {
    type Patterns = (RemoveConstantIfConditionWithRegionHostData, ());
}
