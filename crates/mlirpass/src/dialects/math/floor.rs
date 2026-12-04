//! `math.floor`: its fold (upstream `FloorOp::fold`), in `_fold.rs` with the other math ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::math::FloorOp;

use super::_fold::{MathFold};
use crate::dialects::arith::Folder;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<FloorOp<'a>>> Fold<'a, O> for FloorOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.math(MathFold::Floor)
    }
}
