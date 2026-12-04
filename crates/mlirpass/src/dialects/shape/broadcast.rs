//! `shape.broadcast`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, Dim, OpId, Type, ValueId};
use mlirformat::{shape, tensor};

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::BroadcastOp<'a> {
    type Patterns = (BroadcastConcretizeResultType, (BroadcastFoldConstantOperands, (BroadcastForwardSingleOperand, (SkipLossyCastsBroadcast, (RemoveDuplicateBroadcast, (RemoveEmptyShapeBroadcast, ()))))));
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::BroadcastOp<'a>>> Fold<'a, O> for shape::BroadcastOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::Broadcast)
    }
}

// ---- canonicalization patterns ----

/// `BroadcastConcretizeResultType` (upstream's canonicalization pattern of the name)
pub struct BroadcastConcretizeResultType;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for BroadcastConcretizeResultType {
    const NAME: &'static str = "BroadcastConcretizeResultType";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let rt = b.value_type(b.result(op, 0)).clone();
        if rt.dims().and_then(|d| d.first().copied()) != Some(Dim::DYNAMIC) || !matches!(rt, Type::Shaped(_)) {
            return false;
        }
        let mut max = 0;
        for v in b.operands(op) {
            if let (Type::Shaped(_), Some(d)) = (b.value_type(*v), b.value_type(*v).dims()) {
                if d[0] == Dim::DYNAMIC {
                    return false;
                }
                max = max.max(d[0]);
            }
        }
        let ops = b.operands(op).to_vec();
        rw.set_before(op);
        let ot = types(rw.ssa(), &ops);
        let n = put(rw, (shape::BroadcastOp { ..Default::default() }, shape::BroadcastOp::state(shape::BroadcastOpParts { shapes: ops.to_vec(), shapes_ty: ot, result: Type::tensor(&[max], Type::Index) }, Vec::new(), None)));
        { let new__ = (tensor::CastOp { ..Default::default() }, tensor::CastOp::state(tensor::CastOpParts { source: n, source_ty: rw.ssa().value_type(n).clone(), dest: rt }, Vec::new(), None)); replace_by(rw, op, new__) };
        true
    }
}

/// `BroadcastFoldConstantOperands` (upstream's canonicalization pattern of the name)
pub struct BroadcastFoldConstantOperands;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for BroadcastFoldConstantOperands {
    const NAME: &'static str = "BroadcastFoldConstantOperands";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let mut folded: Vec<i64> = Vec::new();
        let mut kept = Vec::new();
        for v in b.operands(op) {
            if let Some(s) = def_of::<O, shape::ConstShapeOp<'a>>(b, *v).and_then(|c| prop(b, c, "shape")).as_ref().and_then(Shp::ints)
                && let Some(n) = crate::analysis::Broadcast::shape(&folded, &s)
            {
                folded = n;
                continue;
            }
            kept.push(*v);
        }
        if b.operands(op).to_vec().len() - kept.len() < 2 {
            return false;
        }
        let rt = b.value_type(b.result(op, 0)).clone();
        rw.set_before(op);
        let c = put(rw, (shape::ConstShapeOp { shape: Shp::index_tensor(&folded), ..Default::default() }, shape::ConstShapeOp::state(shape::ConstShapeOpParts { result: Type::tensor(&[folded.len() as i64], Type::Index) }, Vec::new(), None)));
        kept.push(c);
        { let o_: &[ValueId] = &kept; { let new__ = (shape::BroadcastOp { ..Default::default() }, shape::BroadcastOp::state(shape::BroadcastOpParts { shapes: o_[0..].to_vec(), shapes_ty: types(rw.ssa(), &o_[0..]), result: rt }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}

/// `BroadcastForwardSingleOperand` (upstream's canonicalization pattern of the name)
pub struct BroadcastForwardSingleOperand;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for BroadcastForwardSingleOperand {
    const NAME: &'static str = "BroadcastForwardSingleOperand";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let [mut v] = b.operands(op).to_vec()[..] else { return false };
        let rt = b.value_type(b.result(op, 0)).clone();
        if *b.value_type(v) != rt {
            rw.set_before(op);
            let vt = rw.ssa().value_type(v).clone();
            v = if Shp::is(&rt, "shape") { put(rw, (shape::FromExtentTensorOp { ..Default::default() }, shape::FromExtentTensorOp::state(shape::FromExtentTensorOpParts { input: v, input_ty: vt, result: rt }, Vec::new(), None))) } else { put(rw, (tensor::CastOp { ..Default::default() }, tensor::CastOp::state(tensor::CastOpParts { source: v, source_ty: vt, dest: rt }, Vec::new(), None))) };
        }
        rw.replace_op(op, &[v]);
        true
    }
}

/// `SkipLossyCastsBroadcast` (upstream's canonicalization pattern of the name)
pub struct SkipLossyCastsBroadcast;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for SkipLossyCastsBroadcast {
    const NAME: &'static str = "SkipLossyCastsBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        skip_lossy_casts(rw, op)
    }
}

/// `RemoveDuplicateBroadcast` (upstream's canonicalization pattern of the name)
pub struct RemoveDuplicateBroadcast;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveDuplicateBroadcast {
    const NAME: &'static str = "RemoveDuplicateBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_duplicate_operands(rw, op)
    }
}

/// `RemoveEmptyShapeBroadcast` (upstream's canonicalization pattern of the name)
pub struct RemoveEmptyShapeBroadcast;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveEmptyShapeBroadcast {
    const NAME: &'static str = "RemoveEmptyShapeBroadcast";

    fn matches(op: &O) -> bool {
        Contains::<shape::BroadcastOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_empty_shape_operands(rw, op)
    }
}
