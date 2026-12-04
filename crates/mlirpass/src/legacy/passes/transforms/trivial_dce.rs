use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlirformat::Error;

use crate::{Body, OpId, Quiet, Rewriter};

/// `trivial-dce` (TrivialDCE.cpp): erases the ops with no uses and no effects but reads, and with
/// `remove-blocks` the blocks control does not reach, in the op's regions and, `recursive`, in
/// the regions nested in them
#[crate::pass("trivial-dce")]
pub struct TrivialDce {
    #[opt("recursive", default = true)]
    recursive: bool,
    #[opt("remove-blocks", default = true)]
    remove_blocks: bool,
}

impl crate::Run for TrivialDce {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let regions = body[op].regions();
        if self.remove_blocks {
            Rewriter::new(body, &mut Quiet).erase_unreachable_blocks(&regions);
        }
        let ops: Vec<OpId> = if self.recursive {
            body.ops_in(op).into_iter().filter(|o| *o != op).collect()
        } else {
            regions.iter().flat_map(|r| body[*r].blocks.clone()).flat_map(|b| body.block_ops(b).to_vec()).collect()
        };
        // users before the values they use: the last op first
        let mut work = ops;
        let mut erased = BTreeSet::new();
        while let Some(o) = work.pop() {
            if erased.contains(&o) || body[o].parent.is_none() || !body.is_trivially_dead(o) {
                continue;
            }
            let inside = body.ops_in(o);
            let defs: Vec<OpId> = inside.iter().flat_map(|n| body[*n].operands()).filter_map(|v| body.def_op(v)).collect();
            erased.extend(inside);
            body.erase(o);
            work.extend(defs.into_iter().filter(|d| !erased.contains(d)));
        }
        Ok(())
    }
}
