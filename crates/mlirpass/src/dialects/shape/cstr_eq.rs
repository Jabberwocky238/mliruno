//! `shape.cstr_eq`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::CstrEqOp<'a> {
    type Patterns = (CstrEqEqOps, ());
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::CstrEqOp<'a>>> Fold<'a, O> for shape::CstrEqOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::CstrEq)
    }
}

// ---- canonicalization patterns ----

/// `CstrEqEqOps` (upstream's canonicalization pattern of the name)
pub struct CstrEqEqOps;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for CstrEqEqOps {
    const NAME: &'static str = "CstrEqEqOps";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrEqOp<'a>>::as_op(op).is_some()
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
