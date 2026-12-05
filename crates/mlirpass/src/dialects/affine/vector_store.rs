//! `affine.vector_store`: its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::AffineVectorStoreOp<'a> {
    type Patterns = (SimplifyAffineVectorStore, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffineVectorStore` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineVectorStore;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineVectorStore {
    const NAME: &'static str = "SimplifyAffineVectorStore";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffineVectorStoreOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 2)
    }
}
