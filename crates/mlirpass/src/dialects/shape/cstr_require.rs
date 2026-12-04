//! `shape.cstr_require`: its fold (upstream `CstrRequireOp::fold`), in `_canonicalize.rs` with the other shape ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::shape;

use super::_canonicalize::{fold, ShapeFold, ShapeRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ShapeRegistry<'a> + Contains<shape::CstrRequireOp<'a>>> Fold<'a, O> for shape::CstrRequireOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::CstrRequire)
    }
}
