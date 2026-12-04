//! `complex.log`: its fold (upstream `LogOp::fold`), in `_fold.rs` with the other complex ops'

use mlircontext::{Contains, OpId, SSA};
use mlirformat::complex::LogOp;

use super::_fold::{fold, ComplexRegistry, Kind};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ComplexRegistry<'a> + Contains<LogOp<'a>>> Fold<'a, O> for LogOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, Kind::Log)
    }
}
