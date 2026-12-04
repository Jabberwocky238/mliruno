//! `index.shru`: its fold (upstream `ShrUOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::ShrUOp;

use super::_fold::Binary;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<ShrUOp<'a>>> Fold<'a, O> for ShrUOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::binary(ssa, op, c, Binary::ShrU)
    }
}
