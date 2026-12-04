//! `tosa.conv2d`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Attribute, Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::Conv2DOp<'a> {
    type Patterns = (FoldPadToConv2d, ());
}

// ---- canonicalization patterns ----

/// `FoldPadToConv2d` (upstream's canonicalization pattern of the name)
pub struct FoldPadToConv2d;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for FoldPadToConv2d {
    const NAME: &'static str = "FoldPadToConv2d";

    fn matches(op: &O) -> bool {
        Contains::<tosa::Conv2DOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let c = rw.ssa().get::<tosa::Conv2DOp<'a>>(op).cloned().expect("the op matched");
        let local_bound = c.local_bound.clone().or(Some(Attribute::Bool(false)));
        let input = tosa::Conv2DOp::input(rw.ssa(), op);
        let Some((src, pad)) = Tf::<O>::fold_pad(rw.ssa(), op, input, &c.pad, None) else { return false };
        // the pad's source in place of the input (operand 0), the padding folded into the op's
        rw.set_operand(op, 0, src);
        rw.update::<tosa::Conv2DOp<'a>>(op, |x| {
                x.pad = pad;
                x.local_bound = local_bound;
        });
        true
    }
}
