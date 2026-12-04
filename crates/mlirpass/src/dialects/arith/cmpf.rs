//! `arith.cmpf`: its fold (upstream `CmpFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::CmpF;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<CmpF<'a>>> Fold<'a, O> for CmpF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Cmpf)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::CmpF, name = "CmpFIntToFPConst")]
    fn cmp_f_int_to_fp_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpF<'a>) -> bool {
        cmpf_int_to_fp_const(rw, op)
    }
