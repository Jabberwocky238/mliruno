//! `arith.cmpf`: its fold (upstream `CmpFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, CmpF};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<CmpF<'a>>> Fold<'a, O> for CmpF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Cmpf)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::CmpF<'a> {
    type Patterns = (CmpFIntToFPConst, ());
}

// ---- canonicalization patterns ----

/// `CmpFIntToFPConst` (upstream's canonicalization pattern of the name)
pub struct CmpFIntToFPConst;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for CmpFIntToFPConst {
    const NAME: &'static str = "CmpFIntToFPConst";

    fn matches(op: &O) -> bool {
        Contains::<arith::CmpF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        cmpf_int_to_fp_const(rw, op)
    }
}
