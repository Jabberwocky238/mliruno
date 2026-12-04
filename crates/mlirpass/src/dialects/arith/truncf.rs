//! `arith.truncf`: its fold (upstream `TruncFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::TruncF;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<TruncF<'a>>> Fold<'a, O> for TruncF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Truncf)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::TruncF, benefit = 2, name = "TruncFSIToFPToSIToFP")]
    fn trunc_fsi_to_fp_to_si_to_fp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncF<'a>) -> bool {
        truncf_of_itofp(rw, op, false)
    }

    #[rewrite(arith::TruncF, benefit = 2, name = "TruncFUIToFPToUIToFP")]
    fn trunc_fui_to_fp_to_ui_to_fp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncF<'a>) -> bool {
        truncf_of_itofp(rw, op, true)
    }
