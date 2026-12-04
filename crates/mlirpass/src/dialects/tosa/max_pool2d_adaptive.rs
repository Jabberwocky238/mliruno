//! `tosa.max_pool2d_adaptive`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::MaxPool2dAdaptiveOp<'a> {
    type Patterns = (MaxPool2dAdaptiveToMaxPool2d, ());
}

// ---- canonicalization patterns ----

/// `MaxPool2dAdaptiveToMaxPool2d` (upstream's canonicalization pattern of the name)
pub struct MaxPool2dAdaptiveToMaxPool2d;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for MaxPool2dAdaptiveToMaxPool2d {
    const NAME: &'static str = "MaxPool2dAdaptiveToMaxPool2d";

    fn matches(op: &O) -> bool {
        Contains::<tosa::MaxPool2dAdaptiveOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let m = rw.ssa().get::<tosa::MaxPool2dAdaptiveOp<'a>>(op).cloned().expect("the op matched");
        let b = rw.ssa();
        let Some([kernel, stride, pad]) = Pool::from_adaptive(b, [tosa::MaxPool2dAdaptiveOp::kernel(b, op), tosa::MaxPool2dAdaptiveOp::stride(b, op), tosa::MaxPool2dAdaptiveOp::pad(b, op)]) else { return false };
        let input = tosa::MaxPool2dAdaptiveOp::input(b, op);
        let state = tosa::MaxPool2dOp::state(tosa::MaxPool2dOpParts { input, input_ty: b.value_type(input).clone(), output: result_ty(b, op) }, Vec::new(), None);
        rw.replace_with(op, tosa::MaxPool2dOp { kernel, stride, pad, nan_mode: m.nan_mode, ..Default::default() }, state);
        true
    }
}
