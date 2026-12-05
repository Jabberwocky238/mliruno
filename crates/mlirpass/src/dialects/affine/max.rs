//! `affine.max`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::Max<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_min_max(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::Max<'a> {
    type Patterns = (SingleResultAffineMax, (DeduplicateAffineMax, (MergeAffineMax, (SimplifyAffineMax, (OrderAffineMax, ())))));
}

// ---- canonicalization patterns ----

/// `SingleResultAffineMax` (upstream's canonicalization pattern of the name)
pub struct SingleResultAffineMax;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SingleResultAffineMax {
    const NAME: &'static str = "SingleResultAffineMax";

    fn matches(op: &O) -> bool {
        Contains::<affine::Max<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        single_result_min_max(rw, op)
    }
}

/// `DeduplicateAffineMax` (upstream's canonicalization pattern of the name)
pub struct DeduplicateAffineMax;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for DeduplicateAffineMax {
    const NAME: &'static str = "DeduplicateAffineMax";

    fn matches(op: &O) -> bool {
        Contains::<affine::Max<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        dedup_min_max(rw, op, MinMax::Max)
    }
}

/// `MergeAffineMax` (upstream's canonicalization pattern of the name)
pub struct MergeAffineMax;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for MergeAffineMax {
    const NAME: &'static str = "MergeAffineMax";

    fn matches(op: &O) -> bool {
        Contains::<affine::Max<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        merge_min_max(rw, op, MinMax::Max)
    }
}

/// `SimplifyAffineMax` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineMax;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineMax {
    const NAME: &'static str = "SimplifyAffineMax";

    fn matches(op: &O) -> bool {
        Contains::<affine::Max<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 0)
    }
}

/// `OrderAffineMax` (upstream's canonicalization pattern of the name)
pub struct OrderAffineMax;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for OrderAffineMax {
    const NAME: &'static str = "OrderAffineMax";

    fn matches(op: &O) -> bool {
        Contains::<affine::Max<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        order_min_max(rw, op, MinMax::Max)
    }
}
