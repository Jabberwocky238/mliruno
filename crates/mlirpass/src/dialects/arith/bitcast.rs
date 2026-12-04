//! `arith.bitcast`: its fold (upstream `BitcastOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::Bitcast;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<Bitcast<'a>>> Fold<'a, O> for Bitcast<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Bitcast)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::Bitcast, benefit = 2)]
    fn bitcast_of_bitcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Bitcast<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::Bitcast>(v), Some(Cast::Bitcast))
    }
