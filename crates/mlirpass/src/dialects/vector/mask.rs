//! `vector.mask`: its fold (upstream `MaskOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::{arith, vector};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::MaskOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Mask)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::MaskOp<'a> {
    type Patterns = (CanonicalizeEmptyMaskOp, ());
}

// ---- canonicalization patterns ----

/// `CanonicalizeEmptyMaskOp` (upstream's canonicalization pattern of the name)
pub struct CanonicalizeEmptyMaskOp;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for CanonicalizeEmptyMaskOp {
    const NAME: &'static str = "CanonicalizeEmptyMaskOp";

    fn matches(op: &O) -> bool {
        Contains::<vector::MaskOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let region = b.region(op, 0);
        let Some(&block) = b.blocks(region).first() else { return false };
        if b.block_len(block) != 1 || b.operands(op).to_vec().len() < 2 {
            return false;
        }
        let y = b.first_op(block).expect("an op in the block");
        let (m, p, v) = (b.operand(op, 0), b.operand(op, 1), b.operand(y, 0));
        let types = types(b, &b.results(op).to_vec());
        let mask_shape = vshape(b.value_type(m)).map(|s| s.0);
        if types.iter().any(|t| vshape(t).map(|s| s.0) != mask_shape) {
            return false;
        }
        { let new__ = (arith::Select { ..Default::default() }, arith::Select::state(arith::SelectParts { condition: m, true_value: v, false_value: p, condition_ty: rw.ssa().value_type(m).clone(), result: types[0].clone() }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}
