//! `arith.cmpi`: its fold (upstream `CmpIOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::CmpI;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<CmpI<'a>>> Fold<'a, O> for CmpI<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Cmpi)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::CmpI, benefit = 3, name = "CmpIExtSI")]
    fn cmp_i_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpI<'a>) -> bool {
        cmpi_of_ext(rw, op, |b, v| b.def_of::<arith::ExtSI>(v))
    }

    #[rewrite(arith::CmpI, benefit = 3, name = "CmpIExtUI")]
    fn cmp_i_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpI<'a>) -> bool {
        cmpi_of_ext(rw, op, |b, v| b.def_of::<arith::ExtUI>(v))
    }
