//! `affine.store`: its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::Store<'a> {
    type Patterns = (SimplifyAffineStore, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffineStore` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineStore;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineStore {
    const NAME: &'static str = "SimplifyAffineStore";

    fn matches(op: &O) -> bool {
        Contains::<affine::Store<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 2)
    }
}
