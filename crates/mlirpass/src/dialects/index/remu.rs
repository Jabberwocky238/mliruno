//! `index.remu`: its fold (upstream `RemUOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::RemUOp;

use super::_fold::Binary;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<RemUOp<'a>>> Fold<'a, O> for RemUOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::binary(ssa, op, c, Binary::RemU)
    }
}
