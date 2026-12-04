//! `complex.im`: its fold (upstream `ImOp::fold`) and its canonicalization pattern (upstream
//! `FoldComponentNegIm`): the part of the negation of a `complex.create` is the negation of that part

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::arith;
use mlirformat::complex::{CreateOp, NegOp, ImOp};

use super::_fold::{def_of, fold, ComplexRegistry, Kind};
use crate::dialects::arith::Fmf;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ComplexRegistry<'a> + Contains<ImOp<'a>>> Fold<'a, O> for ImOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, Kind::Im)
    }
}

/// `FoldComponentNegIm`
pub struct FoldComponentNegIm;

impl<'a, O: ComplexRegistry<'a> + Contains<ImOp<'a>> + Contains<arith::NegF<'a>>> Pattern<'a, O> for FoldComponentNegIm {
    const NAME: &'static str = "FoldComponentNegIm";

    fn matches(op: &O) -> bool {
        Contains::<ImOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(neg) = def_of::<O, NegOp<'a>>(b, b.operand(op, 0)) else { return false };
        let Some(create) = def_of::<O, CreateOp<'a>>(b, b.operand(neg, 0)) else { return false };
        let (v, ty) = (b.operand(create, 1), b.value_type(b.result(op, 0)).clone());
        let state = arith::NegF::state(arith::NegFParts { operand: v, result: ty }, Vec::new(), None);
        rw.replace_with(op, arith::NegF { fastmath: Some(Fmf::NONE.attr()), ..Default::default() }, state);
        true
    }
}

impl<'a, O: ComplexRegistry<'a> + Contains<ImOp<'a>> + Contains<arith::NegF<'a>>> Canonicalize<'a, O> for ImOp<'a> {
    type Patterns = (FoldComponentNegIm, ());
}
