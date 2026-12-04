//! `mpi.comm_size`: its canonicalization pattern (upstream `FoldSize`): the size of the world communicator from the `dlti.map` around it

use mlircontext::{Contains, OpId};
use mlirformat::mpi::CommSizeOp;

use super::_canonicalize::{fold_to_dlti, MpiRegistry, WORLD_SIZE};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldSize`
pub struct FoldSize;

impl<'a, O: MpiRegistry<'a> + Contains<CommSizeOp<'a>>> Pattern<'a, O> for FoldSize {
    const NAME: &'static str = "FoldSize";

    fn matches(op: &O) -> bool {
        Contains::<CommSizeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_to_dlti(rw, op, WORLD_SIZE)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<CommSizeOp<'a>>> Canonicalize<'a, O> for CommSizeOp<'a> {
    type Patterns = (FoldSize, ());
}
