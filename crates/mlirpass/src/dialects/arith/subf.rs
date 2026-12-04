//! `arith.subf`: its fold (upstream `SubFOp::fold`), in `_fold.rs` with the other arith ops'

use mlircontext::{OpId, SSA};
use mlirformat::arith::{self, SubF};

use super::_fold::{ArithFold, ArithRegistry, Folder};
use mlircontext::Contains;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ArithRegistry<'a> + mlircontext::Contains<SubF<'a>>> Fold<'a, O> for SubF<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { ssa, op, c }.fold(ArithFold::Subf)
    }
}

impl<'a, O: ArithRegistry<'a>> Canonicalize<'a, O> for arith::SubF<'a> {
    type Patterns = (SubFOfNegZero, ());
}

// ---- canonicalization patterns ----

/// `SubFOfNegZero` (upstream's canonicalization pattern of the name)
pub struct SubFOfNegZero;

impl<'a, O: ArithRegistry<'a>> Pattern<'a, O> for SubFOfNegZero {
    const NAME: &'static str = "SubFOfNegZero";

    fn matches(op: &O) -> bool {
        Contains::<arith::SubF<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (c, x) = operands2(b, op);
        if prop(b, op, "roundingmode").is_some() {
            return false;
        }
        let neg_zero = constant_of(b, c).and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_float()).is_some_and(|f| f.is_zero() && f.is_negative());
        if !neg_zero {
            return false;
        }
        let fmf = prop(b, op, "fastmath");
        let ty = result_ty(rw.ssa(), op);
        replace_by(rw, op, (arith::NegF { fastmath: fmf, ..Default::default() }, arith::NegF::state(arith::NegFParts { operand: x, result: ty }, Vec::new(), None)));
        true
    }
}
