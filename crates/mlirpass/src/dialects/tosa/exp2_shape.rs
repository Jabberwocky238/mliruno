//! `tosa.exp2_shape`: its fold (upstream `Exp2ShapeOp::fold`), in `_canonicalize.rs` with the other tosa ops'

use mlircontext::{OpId, SSA};
use mlirformat::tosa;

use super::_canonicalize::{Tf, TosaFold, TosaRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::Exp2ShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Exp2Shape)
    }
}
