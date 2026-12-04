//! `shape.assuming`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId};
use mlirformat::shape;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::AssumingOp<'a> {
    type Patterns = (AssumingOpRemoveUnusedResults, (AssumingWithTrue, ()));
}

// ---- canonicalization patterns ----

/// `AssumingOpRemoveUnusedResults` (upstream's canonicalization pattern of the name)
pub struct AssumingOpRemoveUnusedResults;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for AssumingOpRemoveUnusedResults {
    const NAME: &'static str = "AssumingOpRemoveUnusedResults";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let region = b.region(op, 0);
        let body = b.blocks(region)[0];
        let yield_op = b.last_op(body).expect("terminated");
        let results = b.results(op).to_vec();
        let kept: Vec<ValueId> = results.iter().zip(b.operands(yield_op)).filter(|(r, _)| b.has_uses(**r)).map(|(_, y)| *y).collect();
        if kept.len() == b.operands(yield_op).len() {
            return false;
        }
        let witness = b.operand(op, 0);
        let witness_ty = b.value_type(witness).clone();
        rw.set_end(body);
        let state = shape::AssumingYieldOp::state(shape::AssumingYieldOpParts { operands_ty: types(rw.ssa(), &kept), operands: kept.clone() }, Vec::new(), None);
        rw.replace_with(yield_op, shape::AssumingYieldOp::default(), state);
        rw.set_before(op);
        let tys = types(rw.ssa(), &kept);
        // the region of the parts: state makes it empty whatever id it is given; the old one's
        let state = shape::AssumingOp::state(shape::AssumingOpParts { witness, do_region: region, witness_ty, results: tys }, Vec::new(), None);
        let new = rw.create(shape::AssumingOp::default(), state);
        let into = rw.ssa().region(new, 0);
        rw.inline_region(region, into, 0);
        let mut src = rw.ssa().results(new).to_vec().into_iter();
        for r in results {
            if rw.ssa().has_uses(r) {
                let to = src.next().expect("one per used result");
                rw.replace_all_uses(r, to);
            }
        }
        rw.erase_op(op);
        true
    }
}

/// `AssumingWithTrue` (upstream's canonicalization pattern of the name)
pub struct AssumingWithTrue;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for AssumingWithTrue {
    const NAME: &'static str = "AssumingWithTrue";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if def_of::<O, shape::ConstWitnessOp<'a>>(b, b.operand(op, 0)).is_none() {
            return false;
        }
        inline_assuming(rw, op);
        true
    }
}
