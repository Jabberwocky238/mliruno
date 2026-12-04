//! `mpi.isend`: its canonicalization pattern (upstream `FoldCastISend`): its buffer from before a `memref.cast` to a dynamic shape

use mlircontext::{Contains, OpId};
use mlirformat::mpi::ISendOp;

use super::_canonicalize::{fold_cast, MpiRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FoldCastISend`
pub struct FoldCastISend;

impl<'a, O: MpiRegistry<'a> + Contains<ISendOp<'a>>> Pattern<'a, O> for FoldCastISend {
    const NAME: &'static str = "FoldCastISend";

    fn matches(op: &O) -> bool {
        Contains::<ISendOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        fold_cast(rw, op)
    }
}

impl<'a, O: MpiRegistry<'a> + Contains<ISendOp<'a>>> Canonicalize<'a, O> for ISendOp<'a> {
    type Patterns = (FoldCastISend, ());
}
