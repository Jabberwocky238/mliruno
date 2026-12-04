//! `shape.max`: its fold (upstream `MaxOp::fold`), in `_canonicalize.rs` with the other shape ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::shape;

use super::_canonicalize::{fold, ShapeFold, ShapeRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ShapeRegistry<'a> + Contains<shape::MaxOp<'a>>> Fold<'a, O> for shape::MaxOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::Max)
    }
}
