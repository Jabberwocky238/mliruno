//! `index.divu`: its fold (upstream `DivUOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::DivUOp;

use super::_fold::Binary;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<DivUOp<'a>>> Fold<'a, O> for DivUOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::binary(ssa, op, c, Binary::DivU)
    }
}
