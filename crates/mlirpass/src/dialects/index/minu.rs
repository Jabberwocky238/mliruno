//! `index.minu`: its fold (upstream `MinUOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::MinUOp;

use super::_fold::Binary;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<MinUOp<'a>>> Fold<'a, O> for MinUOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::binary(ssa, op, c, Binary::MinU)
    }
}
