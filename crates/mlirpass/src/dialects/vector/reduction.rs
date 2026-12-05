//! `vector.reduction`: its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use mlircontext::{Contains, OpId};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::ReductionOp<'a> {
    type Patterns = (ElideSingleElementReduction, ());
}

// ---- canonicalization patterns ----

/// `ElideSingleElementReduction` (upstream's canonicalization pattern of the name)
pub struct ElideSingleElementReduction;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ElideSingleElementReduction {
    const NAME: &'static str = "ElideSingleElementReduction";

    fn matches(op: &O) -> bool {
        Contains::<vector::ReductionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        if !shape.is_empty() && shape[0] != 1 {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b.operand(m, 0));
        let v = b.operand(op, 0);
        let acc = b.operands(op).to_vec().get(1).copied();
        let fm = b.prop(op, "fastmath");
        rw.set_before(root);
        let mask = mask.map(|m| {
            let r = vrank(&rw.ssa().value_type(m)).unwrap_or(0);
            vextract(rw, m, &vec![0; r])
        });
        let r = vrank(&rw.ssa().value_type(v)).unwrap_or(0);
        let mut result = vextract(rw, v, &vec![0; r]);
        if let Some(a) = acc {
            result = arith_reduction(rw, &k, result, a, fm, mask);
        }
        rw.replace_op(root, &[result]);
        true
    }
}
