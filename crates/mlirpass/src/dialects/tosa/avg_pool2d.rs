//! `tosa.avg_pool2d`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Contains, OpId, Type};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::AvgPool2dOp<'a> {
    type Patterns = (AvgPool2dIsNoOp, ());
}

// ---- canonicalization patterns ----

/// `AvgPool2dIsNoOp` (upstream's canonicalization pattern of the name)
pub struct AvgPool2dIsNoOp;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for AvgPool2dIsNoOp {
    const NAME: &'static str = "AvgPool2dIsNoOp";

    fn matches(op: &O) -> bool {
        Contains::<tosa::AvgPool2dOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let input = b.operand(op, 0);
        if b.value_type(input) != b.value_type(b.result(op, 0)) || !matches!(b.value_type(input).element_type(), Type::Float(_)) {
            return false;
        }
        if constant_of(b, b.operand(op, 1)).is_none() || constant_of(b, b.operand(op, 2)).is_none() || !Pool::of(b, op).unit() {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }
}
