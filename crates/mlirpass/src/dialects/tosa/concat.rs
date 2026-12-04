//! `tosa.concat`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::{tensor, tosa};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::ConcatOp<'a> {
    type Patterns = (ConsecutiveConcatOptimization, (ConcatOptimization, ()));
}

// ---- canonicalization patterns ----

/// `ConsecutiveConcatOptimization` (upstream's canonicalization pattern of the name)
pub struct ConsecutiveConcatOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ConsecutiveConcatOptimization {
    const NAME: &'static str = "ConsecutiveConcatOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let c = rw.ssa().get::<tosa::ConcatOp<'a>>(op).cloned().expect("the op matched");
        let b = rw.ssa();
        let mut operands = Vec::new();
        let mut found = false;
        for v in tosa::ConcatOp::input1(b, op) {
            match def_of::<O, tosa::ConcatOp<'a>>(b, *v) {
                Some(p) if b.get::<tosa::ConcatOp<'a>>(p).is_some_and(|p| p.axis == c.axis) => {
                    found = true;
                    operands.extend(tosa::ConcatOp::input1(b, p).iter().copied());
                }
                _ => operands.push(*v),
            }
        }
        if !found || TosaLevel::of(b, op).is_some_and(|l| operands.len() > l.max_tensor_list_size()) {
            return false;
        }
        // the inputs in place: tosa.concat's one variadic group
        rw.modify(op, |ssa| ssa.set_operand_group(op, 0, &operands));
        true
    }
}

/// `ConcatOptimization` (upstream's canonicalization pattern of the name)
pub struct ConcatOptimization;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for ConcatOptimization {
    const NAME: &'static str = "ConcatOptimization";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ConcatOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let &[input] = b.operands(op) else { return false };
        let ty = result_ty(b, op);
        if *b.value_type(input) != ty {
            let st = b.value_type(input).clone();
            let state = tensor::CastOp::state(tensor::CastOpParts { source: input, source_ty: st, dest: ty }, Vec::new(), None);
            rw.replace_with(op, tensor::CastOp::default(), state);
        } else {
            rw.replace_op(op, &[input]);
        }
        true
    }
}
