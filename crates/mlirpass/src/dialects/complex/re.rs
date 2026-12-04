//! `complex.re`: its fold (upstream `ReOp::fold`) and its canonicalization pattern (upstream
//! `FoldComponentNegRe`): the part of the negation of a `complex.create` is the negation of that part

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::arith;
use mlirformat::complex::{CreateOp, NegOp, ReOp};

use super::_fold::{def_of, fold, ComplexRegistry, Kind};
use crate::dialects::arith::Fmf;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ComplexRegistry<'a> + Contains<ReOp<'a>>> Fold<'a, O> for ReOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, Kind::Re)
    }
}

/// `FoldComponentNegRe`
pub struct FoldComponentNegRe;

impl<'a, O: ComplexRegistry<'a> + Contains<ReOp<'a>> + Contains<arith::NegF<'a>>> Pattern<'a, O> for FoldComponentNegRe {
    const NAME: &'static str = "FoldComponentNegRe";

    fn matches(op: &O) -> bool {
        Contains::<ReOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(neg) = def_of::<O, NegOp<'a>>(b, b.operand(op, 0)) else { return false };
        let Some(create) = def_of::<O, CreateOp<'a>>(b, b.operand(neg, 0)) else { return false };
        let (v, ty) = (b.operand(create, 0), b.value_type(b.result(op, 0)).clone());
        let state = arith::NegF::state(arith::NegFParts { operand: v, result: ty }, Vec::new(), None);
        rw.replace_with(op, arith::NegF { fastmath: Some(Fmf::NONE.attr()), ..Default::default() }, state);
        true
    }
}

impl<'a, O: ComplexRegistry<'a> + Contains<ReOp<'a>> + Contains<arith::NegF<'a>>> Canonicalize<'a, O> for ReOp<'a> {
    type Patterns = (FoldComponentNegRe, ());
}
