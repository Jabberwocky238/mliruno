//! `mpi.send`: its canonicalization pattern (upstream `FoldCastSend`): its buffer from before a `memref.cast` to a dynamic shape

use mlircontext::{Contains, OpId};
use mlirformat::mpi::SendOp;

use super::_canonicalize::{fold_cast, MpiRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldCastSend`
pub struct FoldCastSend;

impl<'a, O: MpiRegistry<'a> + Contains<SendOp<'a>>> Pattern<'a, O> for FoldCastSend {
    const NAME: &'static str = "FoldCastSend";

    fn matches(op: &O) -> bool {
        Contains::<SendOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_cast(rw, op)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<SendOp<'a>>> Canonicalize<'a, O> for SendOp<'a> {
    type Patterns = (FoldCastSend, ());
}
