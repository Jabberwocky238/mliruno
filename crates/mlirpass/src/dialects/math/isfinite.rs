//! `math.isfinite`: its fold (upstream `IsFiniteOp::fold`), in `_fold.rs` with the other math ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::math::IsFiniteOp;

use super::_fold::{MathFold};
use crate::dialects::arith::Folder;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<IsFiniteOp<'a>>> Fold<'a, O> for IsFiniteOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.math(MathFold::Isfinite)
    }
}
