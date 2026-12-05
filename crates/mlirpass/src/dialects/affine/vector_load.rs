//! `affine.vector_load`: its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::AffineVectorLoadOp<'a> {
    type Patterns = (SimplifyAffineVectorLoad, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffineVectorLoad` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineVectorLoad;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineVectorLoad {
    const NAME: &'static str = "SimplifyAffineVectorLoad";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffineVectorLoadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 1)
    }
}
