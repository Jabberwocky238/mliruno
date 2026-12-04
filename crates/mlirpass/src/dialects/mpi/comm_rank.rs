//! `mpi.comm_rank`: its canonicalization pattern (upstream `FoldRank`): the rank of the world communicator from the `dlti.map` around it

use mlircontext::{Contains, OpId};
use mlirformat::mpi::CommRankOp;

use super::_canonicalize::{fold_to_dlti, MpiRegistry, WORLD_RANK};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldRank`
pub struct FoldRank;

impl<'a, O: MpiRegistry<'a> + Contains<CommRankOp<'a>>> Pattern<'a, O> for FoldRank {
    const NAME: &'static str = "FoldRank";

    fn matches(op: &O) -> bool {
        Contains::<CommRankOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_to_dlti(rw, op, WORLD_RANK)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<CommRankOp<'a>>> Canonicalize<'a, O> for CommRankOp<'a> {
    type Patterns = (FoldRank, ());
}
