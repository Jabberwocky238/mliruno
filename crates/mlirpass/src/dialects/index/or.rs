//! `index.or`: its fold (upstream `OrOp::fold`), in `_fold.rs` with the other index ops'

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::index::OrOp;

use super::_fold::Binary;
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<OrOp<'a>>> Fold<'a, O> for OrOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::binary(ssa, op, c, Binary::Or)
    }
}
