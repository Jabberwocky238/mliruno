//! `index.constant`: its fold (upstream `ConstantOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::ConstantOp;

use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<ConstantOp<'a>>> Fold<'a, O> for ConstantOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::constant(ssa, op)
    }
}
