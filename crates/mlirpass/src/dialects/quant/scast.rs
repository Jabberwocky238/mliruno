//! `quant.scast`: its fold (upstream `StorageCastOp::fold`): of a `StorageCastOp`, that one's input

use mlircontext::{Contains, OpId, Registry, SSA};
use mlirformat::quant::StorageCastOp;

use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: Registry + Contains<StorageCastOp<'a>>> Fold<'a, O> for StorageCastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        super::_fold::undo::<O, StorageCastOp<'a>>(ssa, op)
    }
}
