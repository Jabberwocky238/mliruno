//! `tosa.transpose`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::TransposeOp<'a> {
    type Patterns = (ConsolidateTransposeOptimization, (TransposeIsReshape, ()));
}

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::TransposeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Transpose)
    }
}

// ---- canonicalization patterns ----

/// `ConsolidateTransposeOptimization` (upstream's canonicalization pattern of the name)
pub struct ConsolidateTransposeOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ConsolidateTransposeOptimization {
    const NAME: &'static str = "ConsolidateTransposeOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = def_of::<O, tosa::TransposeOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (outer, inner_p) = (perms(b, op), perms(b, inner));
        if outer.len() != inner_p.len() || outer.is_empty() {
            return false;
        }
        let composed: Vec<i64> = outer.iter().map(|p| inner_p[*p as usize]).collect();
        let ty = b.value_type(b.result(op, 0)).clone();
        let src = b.operand(inner, 0);
        let values = composed.iter().map(|p| alloc::format!("{p}").into()).collect();
        { let new__ = (tosa::TransposeOp { perms: Attribute::DenseArray { ty: Type::int(32), values }, ..Default::default() }, tosa::TransposeOp::state(tosa::TransposeOpParts { input1: src, input1_ty: rw.ssa().value_type(src).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `TransposeIsReshape` (upstream's canonicalization pattern of the name)
pub struct TransposeIsReshape;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for TransposeIsReshape {
    const NAME: &'static str = "TransposeIsReshape";

    fn matches(op: &O) -> bool {
        Contains::<tosa::TransposeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let input = b.operand(op, 0);
        if def_of::<O, tosa::TransposeOp<'a>>(b, input).is_some() || b.uses(b.result(op, 0)).iter().any(|u| b.is::<tosa::TransposeOp<'a>>(u.op)) {
            return false;
        }
        let Some(dims) = dims_of(b, input) else { return false };
        if dims.iter().filter(|d| d.is_none()).count() > 1 {
            return false;
        }
        let p = perms(b, op);
        let moved: Vec<i64> = p.iter().copied().filter(|i| dims[*i as usize] != Some(1)).collect();
        if moved.windows(2).any(|w| w[0] > w[1]) {
            return false;
        }
        let shape: Vec<i64> = p.iter().map(|i| dims[*i as usize].unwrap_or(i64::MIN)).collect();
        let ty = b.value_type(b.result(op, 0)).clone();
        rw.set_before(op);
        let s = const_shape(rw, &shape);
        { let new__ = (tosa::ReshapeOp { ..Default::default() }, tosa::ReshapeOp::state(tosa::ReshapeOpParts { input1: input, shape: s, input1_ty: rw.ssa().value_type(input).clone(), shape_ty: rw.ssa().value_type(s).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
