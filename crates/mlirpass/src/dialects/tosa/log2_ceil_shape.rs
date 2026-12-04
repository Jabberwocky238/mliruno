//! `tosa.log2_ceil_shape`: its fold (upstream `Log2CeilShapeOp::fold`), in `_canonicalize.rs` with the other tosa ops'

use mlircontext::{OpId, SSA};
use mlirformat::tosa;

use super::_canonicalize::{Tf, TosaFold, TosaRegistry};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::Log2CeilShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Log2CeilShape)
    }
}
