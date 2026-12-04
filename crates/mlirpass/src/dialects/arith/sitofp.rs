//! `arith.sitofp`: its fold (upstream `SIToFPOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::SIToFP;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SIToFP<'a>>> Fold<'a, O> for SIToFP<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Sitofp)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::SIToFP, benefit = 2, name = "SIToFPOfExtSI")]
    fn si_to_fp_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtSI>(v), Some(Cast::SIToFP))
    }

    #[rewrite(arith::SIToFP, benefit = 2, name = "SIToFPOfExtUI")]
    fn si_to_fp_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::UIToFP))
    }
