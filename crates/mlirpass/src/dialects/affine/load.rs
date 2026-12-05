//! `affine.load`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::Load<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_load(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::Load<'a> {
    type Patterns = (SimplifyAffineLoad, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffineLoad` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineLoad;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineLoad {
    const NAME: &'static str = "SimplifyAffineLoad";

    fn matches(op: &O) -> bool {
        Contains::<affine::Load<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 1)
    }
}
