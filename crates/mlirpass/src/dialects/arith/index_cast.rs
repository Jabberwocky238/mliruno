//! `arith.index_cast`: its fold (upstream `IndexCastOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::IndexCast;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<IndexCast<'a>>> Fold<'a, O> for IndexCast<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::IndexCast)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::IndexCast, benefit = 2, name = "IndexCastOfExtSI")]
    fn index_cast_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::IndexCast<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtSI>(v), Some(Cast::IndexCast))
    }
