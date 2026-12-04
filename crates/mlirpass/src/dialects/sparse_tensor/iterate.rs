//! `sparse_tensor.iterate`: its canonicalization pattern (upstream `RemoveUnusedLvlCrds`): the
//! coordinates of levels the body does not use are not produced

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Registry};
use mlirformat::sparse_tensor::IterateOp;

use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// Drops the block arguments of unused level coordinates and their bits from `crdUsedLvls`
pub struct RemoveUnusedLvlCrds;

impl<'a, O: Registry + Contains<IterateOp<'a>>> Pattern<'a, O> for RemoveUnusedLvlCrds {
    const NAME: &'static str = "RemoveUnusedLvlCrds";

    fn matches(op: &O) -> bool {
        Contains::<IterateOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        const LEVELS: u32 = 64;
        let b = rw.ssa();
        let Some(it) = b.get::<IterateOp<'a>>(op) else { return false };
        let Attribute::Int { lit, .. } = &it.crd_used_lvls else { return false };
        let Ok(used) = lit.parse::<u64>() else { return false };
        let Some(&block) = b.regions(op).first().and_then(|r| b.blocks(*r).first()) else { return false };
        let args = b.args(block);
        let Some(iter_args) = args.len().checked_sub(1 + used.count_ones() as usize) else { return false };
        let (mut kept, mut dead) = (0u64, Vec::new());
        let mut at = iter_args;
        for lvl in (0..LEVELS).filter(|l| used >> l & 1 == 1) {
            if b.has_uses(args[at]) {
                kept |= 1 << lvl;
            } else {
                dead.push(at);
            }
            at += 1;
        }
        if dead.is_empty() {
            return false;
        }
        rw.modify(op, |ssa| {
            if let Some(it) = ssa.get_mut::<IterateOp<'a>>(op) {
                it.crd_used_lvls = Attribute::i64(kept as i64);
            }
            // the last first: the indices of the others stay
            for &i in dead.iter().rev() {
                ssa.erase_arg(block, i);
            }
        });
        true
    }
}

impl<'a, O: Registry + Contains<IterateOp<'a>>> Canonicalize<'a, O> for IterateOp<'a> {
    type Patterns = (RemoveUnusedLvlCrds, ());
}
