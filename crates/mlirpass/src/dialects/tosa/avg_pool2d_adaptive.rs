//! `tosa.avg_pool2d_adaptive`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::AvgPool2dAdaptiveOp<'a> {
    type Patterns = (AvgPool2dAdaptiveToAvgPool2d, ());
}

// ---- canonicalization patterns ----

/// `AvgPool2dAdaptiveToAvgPool2d` (upstream's canonicalization pattern of the name)
pub struct AvgPool2dAdaptiveToAvgPool2d;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for AvgPool2dAdaptiveToAvgPool2d {
    const NAME: &'static str = "AvgPool2dAdaptiveToAvgPool2d";

    fn matches(op: &O) -> bool {
        Contains::<tosa::AvgPool2dAdaptiveOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let a = rw.ssa().get::<tosa::AvgPool2dAdaptiveOp<'a>>(op).cloned().expect("the op matched");
        let b = rw.ssa();
        let Some([kernel, stride, pad]) = Pool::from_adaptive(b, [tosa::AvgPool2dAdaptiveOp::kernel(b, op), tosa::AvgPool2dAdaptiveOp::stride(b, op), tosa::AvgPool2dAdaptiveOp::pad(b, op)]) else { return false };
        let (input, input_zp, output_zp) = (tosa::AvgPool2dAdaptiveOp::input(b, op), tosa::AvgPool2dAdaptiveOp::input_zp(b, op), tosa::AvgPool2dAdaptiveOp::output_zp(b, op));
        let parts = tosa::AvgPool2dOpParts { input, input_zp, output_zp, input_ty: b.value_type(input).clone(), input_zp_ty: b.value_type(input_zp).clone(), output_zp_ty: b.value_type(output_zp).clone(), output: result_ty(b, op) };
        let state = tosa::AvgPool2dOp::state(parts, Vec::new(), None);
        rw.replace_with(op, tosa::AvgPool2dOp { kernel, stride, pad, acc_type: a.acc_type, ..Default::default() }, state);
        true
    }
}
