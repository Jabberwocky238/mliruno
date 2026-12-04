//! `math.tan`: its fold (upstream `TanOp::fold`), in `_fold.rs` with the other math ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::math::TanOp;

use super::_fold::{MathFold, Libm};
use crate::dialects::arith::Folder;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<TanOp<'a>>> Fold<'a, O> for TanOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.math(MathFold::Libm(Libm::tan))
    }
}
