//! `mpi.irecv`: its canonicalization pattern (upstream `FoldCastIRecv`): its buffer from before a `memref.cast` to a dynamic shape

use mlircontext::{Contains, OpId};
use mlirformat::mpi::IRecvOp;

use super::_canonicalize::{fold_cast, MpiRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldCastIRecv`
pub struct FoldCastIRecv;

impl<'a, O: MpiRegistry<'a> + Contains<IRecvOp<'a>>> Pattern<'a, O> for FoldCastIRecv {
    const NAME: &'static str = "FoldCastIRecv";

    fn matches(op: &O) -> bool {
        Contains::<IRecvOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_cast(rw, op)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<IRecvOp<'a>>> Canonicalize<'a, O> for IRecvOp<'a> {
    type Patterns = (FoldCastIRecv, ());
}
