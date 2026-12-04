//! `arith.index_castui`: its fold (upstream `IndexCastUIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::IndexCastUI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<IndexCastUI<'a>>> Fold<'a, O> for IndexCastUI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::IndexCastui)
    }
}
