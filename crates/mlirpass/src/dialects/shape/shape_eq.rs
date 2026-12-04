//! `shape.shape_eq`: its fold (upstream `ShapeEqOp::fold`), in `_canonicalize.rs` with the other shape ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::shape;

use super::_canonicalize::{fold, ShapeFold, ShapeRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ShapeRegistry<'a> + Contains<shape::ShapeEqOp<'a>>> Fold<'a, O> for shape::ShapeEqOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::ShapeEq)
    }
}
