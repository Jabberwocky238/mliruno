//! `math.exp2`: its fold (upstream `Exp2Op::fold`), in `_fold.rs` with the other math ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::math::Exp2Op;

use super::_fold::{MathFold, Libm};
use crate::dialects::arith::Folder;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<Exp2Op<'a>>> Fold<'a, O> for Exp2Op<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.math(MathFold::Libm(Libm::exp2))
    }
}
