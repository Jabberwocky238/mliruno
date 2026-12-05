//! `affine.min`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::Min<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_min_max(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::Min<'a> {
    type Patterns = (SingleResultAffineMin, (DeduplicateAffineMin, (MergeAffineMin, (SimplifyAffineMin, (OrderAffineMin, ())))));
}

// ---- canonicalization patterns ----

/// `SingleResultAffineMin` (upstream's canonicalization pattern of the name)
pub struct SingleResultAffineMin;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SingleResultAffineMin {
    const NAME: &'static str = "SingleResultAffineMin";

    fn matches(op: &O) -> bool {
        Contains::<affine::Min<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        single_result_min_max(rw, op)
    }
}

/// `DeduplicateAffineMin` (upstream's canonicalization pattern of the name)
pub struct DeduplicateAffineMin;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for DeduplicateAffineMin {
    const NAME: &'static str = "DeduplicateAffineMin";

    fn matches(op: &O) -> bool {
        Contains::<affine::Min<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        dedup_min_max(rw, op, MinMax::Min)
    }
}

/// `MergeAffineMin` (upstream's canonicalization pattern of the name)
pub struct MergeAffineMin;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for MergeAffineMin {
    const NAME: &'static str = "MergeAffineMin";

    fn matches(op: &O) -> bool {
        Contains::<affine::Min<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        merge_min_max(rw, op, MinMax::Min)
    }
}

/// `SimplifyAffineMin` (upstream's canonicalization pattern of the name)
pub struct SimplifyAffineMin;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SimplifyAffineMin {
    const NAME: &'static str = "SimplifyAffineMin";

    fn matches(op: &O) -> bool {
        Contains::<affine::Min<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        simplify_in_place(rw, op, 0)
    }
}

/// `OrderAffineMin` (upstream's canonicalization pattern of the name)
pub struct OrderAffineMin;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for OrderAffineMin {
    const NAME: &'static str = "OrderAffineMin";

    fn matches(op: &O) -> bool {
        Contains::<affine::Min<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        order_min_max(rw, op, MinMax::Min)
    }
}
