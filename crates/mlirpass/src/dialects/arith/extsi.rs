//! `arith.extsi`: its fold (upstream `ExtSIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::ExtSI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<ExtSI<'a>>> Fold<'a, O> for ExtSI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Extsi)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::ExtSI, benefit = 2, name = "ExtSIOfExtUI")]
    fn ext_si_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::ExtSI<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::ExtUI))
    }
