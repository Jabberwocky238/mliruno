//! `mpi.recv`: its canonicalization pattern (upstream `FoldCastRecv`): its buffer from before a `memref.cast` to a dynamic shape

use mlircontext::{Contains, OpId};
use mlirformat::mpi::RecvOp;

use super::_canonicalize::{fold_cast, MpiRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldCastRecv`
pub struct FoldCastRecv;

impl<'a, O: MpiRegistry<'a> + Contains<RecvOp<'a>>> Pattern<'a, O> for FoldCastRecv {
    const NAME: &'static str = "FoldCastRecv";

    fn matches(op: &O) -> bool {
        Contains::<RecvOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_cast(rw, op)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<RecvOp<'a>>> Canonicalize<'a, O> for RecvOp<'a> {
    type Patterns = (FoldCastRecv, ());
}
