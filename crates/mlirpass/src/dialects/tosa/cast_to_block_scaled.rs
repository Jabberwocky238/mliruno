//! `tosa.cast_to_block_scaled`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::tosa;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::CastToBlockScaledOp<'a> {
    type Patterns = (CancellingCastToFromBlockScaled, ());
}

// ---- canonicalization patterns ----

/// `CancellingCastToFromBlockScaled` (upstream's canonicalization pattern of the name)
pub struct CancellingCastToFromBlockScaled;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for CancellingCastToFromBlockScaled {
    const NAME: &'static str = "CancellingCastToFromBlockScaled";

    fn matches(op: &O) -> bool {
        Contains::<tosa::CastToBlockScaledOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(from) = def_of::<O, tosa::CastFromBlockScaledOp<'a>>(b, b.operand(op, 0)) else { return false };
        let (data, scale) = (b.operand(from, 0), b.operand(from, 1));
        let r = b.results(op);
        if b.value_type(data) != b.value_type(r[0]) || b.value_type(scale) != b.value_type(r[1]) || prop(b, from, "block_size") != prop(b, op, "block_size") {
            return false;
        }
        rw.replace_op(op, &[data, scale]);
        true
    }
}
