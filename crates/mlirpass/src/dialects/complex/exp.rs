//! `complex.exp`: its fold (upstream `ExpOp::fold`), in `_fold.rs` with the other complex ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::complex::ExpOp;

use super::_fold::{fold, ComplexRegistry, Kind};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ComplexRegistry<'a> + Contains<ExpOp<'a>>> Fold<'a, O> for ExpOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, Kind::Exp)
    }
}
