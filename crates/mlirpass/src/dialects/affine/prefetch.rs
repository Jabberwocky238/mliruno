//! `affine.prefetch`: its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::AffinePrefetchOp<'a> {
    type Patterns = (SimplifyAffinePrefetch, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffinePrefetch` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffinePrefetch;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffinePrefetch {
    const NAME: &'static str = "SimplifyAffinePrefetch";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffinePrefetchOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 1)
    }
}
