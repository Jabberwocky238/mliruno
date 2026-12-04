//! `tosa.cast`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, FloatKind, OpId, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::CastOp<'a> {
    type Patterns = (NonNarrowingCastsOptimization, (CancellingBlockScaledCastsOptimization, ()));
}

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::CastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Cast)
    }
}

// ---- canonicalization patterns ----

/// `NonNarrowingCastsOptimization` (upstream's canonicalization pattern of the name)
pub struct NonNarrowingCastsOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for NonNarrowingCastsOptimization {
    const NAME: &'static str = "NonNarrowingCastsOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tosa::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(inner, 0);
        let (i, m, o) = (b.value_type(src).element_type(), b.value_type(b.result(inner, 0)).element_type(), b.value_type(b.result(op, 0)).element_type());
        let Some([ik, mk, ok]) = [i, m, o].map(CastKind::of).into_iter().collect::<Option<Vec<_>>>().and_then(|v| <[CastKind; 3]>::try_from(v).ok()) else { return false };
        if !CastKind::allowed(ik, ok) || ik.narrows_to(mk) {
            return false;
        }
        let ty = b.value_type(b.result(op, 0)).clone();
        { let new__ = (tosa::CastOp { ..Default::default() }, tosa::CastOp::state(tosa::CastOpParts { input: src, input_ty: rw.ssa().value_type(src).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `CancellingBlockScaledCastsOptimization` (upstream's canonicalization pattern of the name)
pub struct CancellingBlockScaledCastsOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for CancellingBlockScaledCastsOptimization {
    const NAME: &'static str = "CancellingBlockScaledCastsOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::CastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tosa::CastOp<'a>>(b, b.operand(op, 0)) else { return false };
        let src = b.operand(inner, 0);
        let block_scaled = matches!(b.value_type(src).element_type(), Type::Extended(e) if e.name == "tosa.block_scaled");
        if !block_scaled || b.value_type(src) != b.value_type(b.result(op, 0)) || *b.value_type(b.result(inner, 0)).element_type() != Type::Float(FloatKind::F32) {
            return false;
        }
        rw.replace_op(op, &[src]);
        true
    }
}
