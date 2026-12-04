//! `shape.is_broadcastable`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::IsBroadcastableOp<'a> {
    type Patterns = (RemoveDuplicateIsBroadcastable, ());
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::IsBroadcastableOp<'a>>> Fold<'a, O> for shape::IsBroadcastableOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::IsBroadcastable)
    }
}

// ---- canonicalization patterns ----

/// `RemoveDuplicateIsBroadcastable` (upstream's canonicalization pattern of the name)
pub struct RemoveDuplicateIsBroadcastable;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveDuplicateIsBroadcastable {
    const NAME: &'static str = "RemoveDuplicateIsBroadcastable";

    fn matches(op: &O) -> bool {
        Contains::<shape::IsBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_duplicate_operands(rw, op)
    }
}
