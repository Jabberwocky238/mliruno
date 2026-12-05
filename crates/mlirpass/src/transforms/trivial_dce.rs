//! `trivial-dce` (upstream `TrivialDCE.cpp`): erases the ops with no used result and no effect,
//! and with `remove-blocks` the blocks control does not reach, in the op's regions and, with
//! `recursive`, in the regions nested in them

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use mlircontext::{Error, OpId, SSA};
use moremath::Executor;

use crate::analysis::is_trivially_dead;
use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// `trivial-dce`
pub struct TrivialDce;

impl<'a, O: mlirformat::Registry<'a>, X: Executor + Sync> Pass<'a, O, X> for TrivialDce {
    const NAME: &'static str = "trivial-dce";
    const OPTIONS: &'static [&'static str] = &["recursive", "remove-blocks"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        let (recursive, remove_blocks) = (o.flag("recursive", true)?, o.flag("remove-blocks", true)?);
        let regions = ssa.regions(op).to_vec();
        if remove_blocks {
            Rewriter::new(ssa).erase_unreachable_blocks(&regions);
        }
        let mut work: Vec<OpId> = if recursive {
            ssa.preorder(op).skip(1).collect()
        } else {
            regions.iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).collect()
        };
        // users before the values they use: the last op first
        let mut erased = BTreeSet::new();
        while let Some(o) = work.pop() {
            if erased.contains(&o) || !ssa.contains(o) || !is_trivially_dead(ssa, o) {
                continue;
            }
            let inside: Vec<OpId> = ssa.preorder(o).collect();
            let defs: Vec<OpId> = inside.iter().flat_map(|n| ssa.operands(*n)).filter_map(|v| ssa.defining_op(*v)).collect();
            erased.extend(inside);
            ssa.erase(o);
            work.extend(defs.into_iter().filter(|d| !erased.contains(d)));
        }
        Ok(())
    }
}
