//! `vector.broadcast`: its fold (upstream `BroadcastOp::fold`, in `_canonicalize.rs` with the other vector ops'); its canonicalization patterns (upstream `VectorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::vector;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: VectorRegistry<'a>> Fold<'a, O> for vector::BroadcastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(VectorFold::Broadcast)
    }
}

impl<'a, O: VectorRegistry<'a>> Canonicalize<'a, O> for vector::BroadcastOp<'a> {
    type Patterns = (BroadcastToShapeCast, (BroadcastFolder, ()));
}

// ---- canonicalization patterns ----

/// `BroadcastToShapeCast` (upstream's canonicalization pattern of the name)
pub struct BroadcastToShapeCast;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for BroadcastToShapeCast {
    const NAME: &'static str = "BroadcastToShapeCast";

    fn matches(op: &O) -> bool {
        Contains::<vector::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let rt = b.result_ty(op);
        let (Some((ss, _)), Some((ds, _))) = (vshape(b.value_type(src)), vshape(&rt)) else { return false };
        if ss.iter().product::<i64>() != ds.iter().product::<i64>() {
            return false;
        }
        { let new__ = (vector::ShapeCastOp { ..Default::default() }, vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: src, source_ty: rw.ssa().value_type(src).clone(), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `BroadcastFolder` (upstream's canonicalization pattern of the name)
pub struct BroadcastFolder;

impl<'a, O: VectorRegistry<'a>> Pattern<'a, O> for BroadcastFolder {
    const NAME: &'static str = "BroadcastFolder";

    fn matches(op: &O) -> bool {
        Contains::<vector::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(inner) = b.def_of::<vector::BroadcastOp<'a>>(b.operand(op, 0)) else { return false };
        let (s, rt) = (b.operand(inner, 0), b.result_ty(op));
        replace_broadcast(rw, op, s, rt)
    }
}
