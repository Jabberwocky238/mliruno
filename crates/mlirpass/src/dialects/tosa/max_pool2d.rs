//! `tosa.max_pool2d`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Attribute, Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::MaxPool2dOp<'a> {
    type Patterns = (MaxPool2dIsNoOp, (FoldPadToMaxPool2d, ()));
}

// ---- canonicalization patterns ----

/// `MaxPool2dIsNoOp` (upstream's canonicalization pattern of the name)
pub struct MaxPool2dIsNoOp;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for MaxPool2dIsNoOp {
    const NAME: &'static str = "MaxPool2dIsNoOp";

    fn matches(op: &O) -> bool {
        Contains::<tosa::MaxPool2dOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let input = b.operand(op, 0);
        let propagate = !matches!(prop(b, op, "nan_mode"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|m| m.contains("IGNORE")));
        if b.value_type(input) == b.value_type(b.result(op, 0)) && Pool::of(b, op).unit() && propagate {
            rw.replace_op(op, &[input]);
            return true;
        }
        let (Some(i), Some(o)) = (dims_of(b, input), dims_of(b, b.result(op, 0))) else { return false };
        let unit = |d: &[Option<i64>]| d.iter().all(Option::is_some) && d.get(1) == Some(&Some(1)) && d.get(2) == Some(&Some(1));
        if !unit(&i) || !unit(&o) {
            return false;
        }
        rw.replace_op(op, &[input]);
        true
    }
}

/// `FoldPadToMaxPool2d` (upstream's canonicalization pattern of the name)
pub struct FoldPadToMaxPool2d;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for FoldPadToMaxPool2d {
    const NAME: &'static str = "FoldPadToMaxPool2d";

    fn matches(op: &O) -> bool {
        Contains::<tosa::MaxPool2dOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let c = rw.ssa().get::<tosa::MaxPool2dOp<'a>>(op).cloned().expect("the op matched");
        let input = tosa::MaxPool2dOp::input(rw.ssa(), op);
        let Some((src, pad)) = Tf::<O>::fold_pad(rw.ssa(), op, input, &c.pad, Some(&c.kernel)) else { return false };
        // the pad's source in place of the input (operand 0), the padding folded into the op's
        rw.set_operand(op, 0, src);
        rw.update::<tosa::MaxPool2dOp<'a>>(op, |x| {
                x.pad = pad;
        });
        true
    }
}
