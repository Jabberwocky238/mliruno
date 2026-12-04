//! `arith.subf`: its fold (upstream `SubFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::SubF;

use super::_fold::{ArithFold, ArithRegistry, Folder};
use crate::rewrite::{Fold, FoldResult, Operands};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubF<'a>>> Fold<'a, O> for SubF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Subf)
    }
}

// ---- canonicalization patterns: legacy code moved here as it was, to port onto SSA<O> ----

    #[rewrite(arith::SubF, name = "SubFOfNegZero")]
    fn sub_f_of_neg_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubF<'a>) -> bool {
        let b = &*rw.body;
        let (c, x) = b.operands2(op);
        if b[op].get("roundingmode").is_some() {
            return false;
        }
        let neg_zero = b.constant_of(c).and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_float()).is_some_and(|f| f.is_zero() && f.is_negative());
        if !neg_zero {
            return false;
        }
        let fmf = b[op].get("fastmath");
        let ty = rw.body.result_ty(op);
        rw.replace_by(op, arith::NegF { operand: x, fastmath: fmf, result: ty, ..Default::default() });
        true
    }
