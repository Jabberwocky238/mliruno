//! `tosa.row_gather`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Const, Contains, OpId, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::RowGatherOp<'a> {
    type Patterns = (RowGatherToGather, ());
}

// ---- canonicalization patterns ----

/// `RowGatherToGather` (upstream's canonicalization pattern of the name)
pub struct RowGatherToGather;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for RowGatherToGather {
    const NAME: &'static str = "RowGatherToGather";

    fn matches(op: &O) -> bool {
        Contains::<tosa::RowGatherOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let one = constant_of(b, b.operand(op, 2)).and_then(|a| Const::try_from(&a).ok()).filter(|k| matches!(k.ty.element_type(), Type::Integer { .. }) && k.ty.element_count() == Some(1)).and_then(|k| k.at(0).int());
        if !one.is_some_and(|i| i.signed() as i32 == 1) {
            return false;
        }
        let (values, indices, ty) = (b.operand(op, 0), b.operand(op, 1), b.value_type(b.result(op, 0)).clone());
        { let new__ = (tosa::GatherOp { ..Default::default() }, tosa::GatherOp::state(tosa::GatherOpParts { values, indices, values_ty: rw.ssa().value_type(values).clone(), indices_ty: rw.ssa().value_type(indices).clone(), output: ty }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
