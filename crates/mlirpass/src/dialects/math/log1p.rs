//! `math.log1p`: its fold (upstream `Log1pOp::fold`), in `_fold.rs` with the other math ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::math::Log1pOp;

use super::_fold::{MathFold, Libm};
use crate::dialects::arith::Folder;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<Log1pOp<'a>>> Fold<'a, O> for Log1pOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.math(MathFold::Libm(Libm::log1p))
    }
}
