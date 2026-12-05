//! `vector.multi_reduction`: its fold (upstream `MultiDimReductionOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::MultiDimReductionOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::MultiReduction)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::MultiDimReductionOp<'a> {
    type Patterns = (ElideUnitDimsInMultiDimReduction, ());
}

// ---- canonicalization patterns ----

/// `ElideUnitDimsInMultiDimReduction` (upstream's canonicalization pattern of the name)
pub struct ElideUnitDimsInMultiDimReduction;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for ElideUnitDimsInMultiDimReduction {
    const NAME: &'static str = "ElideUnitDimsInMultiDimReduction";

    fn matches(op: &O) -> bool {
        Contains::<vector::MultiDimReductionOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (shape, _) = vshape(&b.operand_ty(op, 0)).unwrap_or_default();
        let reduced = b.dense_array(op, "reduction_dims");
        if shape.iter().enumerate().any(|(i, d)| reduced.contains(&(i as i64)) && *d != 1) {
            return false;
        }
        let Some(k) = kind(b, op) else { return false };
        let mask_op = masking_op(b, op);
        let root = mask_op.unwrap_or(op);
        let mask = mask_op.map(|m| b.operand(m, 0));
        let (src, acc) = (b.operand(op, 0), b.operand(op, 1));
        let dt = b.result_ty(op);
        rw.set_before(root);
        let (cast, mask) = if let Some((ds, dsc)) = vshape(&dt) {
            let mask = mask.map(|m| {
                let mt = Type::vector(&ds, &dsc, Type::int(1));
                let o = { let new__ = (vector::ShapeCastOp { ..Default::default() }, vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: m, source_ty: rw.ssa().value_type(m).clone(), result: mt }, Vec::new(), None)); emit(rw, new__) };
                rw.ssa().result(o, 0)
            });
            let o = { let new__ = (vector::ShapeCastOp { ..Default::default() }, vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), result: dt }, Vec::new(), None)); emit(rw, new__) };
            (rw.ssa().result(o, 0), mask)
        } else {
            let mask = mask.map(|m| {
                let r = vrank(&rw.ssa().value_type(m)).unwrap_or(0);
                vextract(rw, m, &vec![0; r])
            });
            let r = vrank(&rw.ssa().value_type(src)).unwrap_or(0);
            (vextract(rw, src, &vec![0; r]), mask)
        };
        let r = arith_reduction(rw, &k, acc, cast, None, mask);
        rw.replace_op(root, &[r]);
        true
    }
}
