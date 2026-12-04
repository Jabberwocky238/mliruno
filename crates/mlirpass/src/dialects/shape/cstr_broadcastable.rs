//! `shape.cstr_broadcastable`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::CstrBroadcastableOp<'a> {
    type Patterns = (SkipLossyCastsCstrBroadcastable, (CstrBroadcastableEqOps, (RemoveDuplicateCstrBroadcastable, (RemoveEmptyShapeCstrBroadcastable, ()))));
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::CstrBroadcastableOp<'a>>> Fold<'a, O> for shape::CstrBroadcastableOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::CstrBroadcastable)
    }
}

// ---- canonicalization patterns ----

/// `SkipLossyCastsCstrBroadcastable` (upstream's canonicalization pattern of the name)
pub struct SkipLossyCastsCstrBroadcastable;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for SkipLossyCastsCstrBroadcastable {
    const NAME: &'static str = "SkipLossyCastsCstrBroadcastable";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        skip_lossy_casts(rw, op)
    }
}

/// `CstrBroadcastableEqOps` (upstream's canonicalization pattern of the name)
pub struct CstrBroadcastableEqOps;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for CstrBroadcastableEqOps {
    const NAME: &'static str = "CstrBroadcastableEqOps";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if !b.operands(op).to_vec().windows(2).all(|w| w[0] == w[1]) {
            return false;
        }
        let ty = b.value_type(b.result(op, 0)).clone();
        replace_by(rw, op, (shape::ConstWitnessOp { passing: Attribute::Bool(true), ..Default::default() }, shape::ConstWitnessOp::state(shape::ConstWitnessOpParts { result: ty }, Vec::new(), None)));
        true
    }
}

/// `RemoveDuplicateCstrBroadcastable` (upstream's canonicalization pattern of the name)
pub struct RemoveDuplicateCstrBroadcastable;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveDuplicateCstrBroadcastable {
    const NAME: &'static str = "RemoveDuplicateCstrBroadcastable";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_duplicate_operands(rw, op)
    }
}

/// `RemoveEmptyShapeCstrBroadcastable` (upstream's canonicalization pattern of the name)
pub struct RemoveEmptyShapeCstrBroadcastable;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveEmptyShapeCstrBroadcastable {
    const NAME: &'static str = "RemoveEmptyShapeCstrBroadcastable";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_empty_shape_operands(rw, op)
    }
}
