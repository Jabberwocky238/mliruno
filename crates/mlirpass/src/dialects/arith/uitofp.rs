//! `arith.uitofp`: its fold (upstream `UIToFPOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::UIToFP;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<UIToFP<'a>>> Fold<'a, O> for UIToFP<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Uitofp)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::UIToFP, benefit = 2, name = "UIToFPOfExtUI")]
    fn ui_to_fp_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::UIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::UIToFP))
    }
