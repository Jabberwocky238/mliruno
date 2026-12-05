//! `affine.apply`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::Apply<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_apply(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::Apply<'a> {
    type Patterns = (SimplifyAffineApply, ());
}

// ---- canonicalization patterns ----

/// `SimplifyAffineApply` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineApply;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineApply {
    const NAME: &'static str = "SimplifyAffineApply";

    fn matches(op: &O) -> bool {
        Contains::<affine::Apply<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 0)
    }
}
