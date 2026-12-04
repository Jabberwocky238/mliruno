//! `shape.assuming_all`: its canonicalization patterns (upstream `ShapeCanonicalization.td`, `Shape.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId};
use mlirformat::shape;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: ShapeRegistry<'a>> Canonicalize<'a, O> for shape::AssumingAllOp<'a> {
    type Patterns = (MergeAssumingAllOps, (AssumingAllOneOp, (AssumingAllOfCstrBroadcastable, (AssumingAllToCstrEqCanonicalization, (RemoveDuplicateAssumingAll, ())))));
}

impl<'a, O: ShapeRegistry<'a> + Contains<shape::AssumingAllOp<'a>>> Fold<'a, O> for shape::AssumingAllOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        fold(ssa, op, c, ShapeFold::AssumingAll)
    }
}

// ---- canonicalization patterns ----

/// `MergeAssumingAllOps` (upstream's canonicalization pattern of the name)
pub struct MergeAssumingAllOps;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for MergeAssumingAllOps {
    const NAME: &'static str = "MergeAssumingAllOps";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingAllOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let mut ops = Vec::new();
        for v in b.operands(op) {
            match def_of::<O, shape::AssumingAllOp<'a>>(b, *v) {
                Some(a) => ops.extend(b.operands(a).to_vec().iter().copied()),
                None => ops.push(*v),
            }
        }
        if ops.len() == b.operands(op).to_vec().len() {
            return false;
        }
        let ty = b.value_type(b.result(op, 0)).clone();
        { let o_: &[ValueId] = &ops; replace_by(rw, op, (shape::AssumingAllOp { ..Default::default() }, shape::AssumingAllOp::state(shape::AssumingAllOpParts { inputs: o_[0..].to_vec(), inputs_ty: ty.clone(), result: ty }, Vec::new(), None))) };
        true
    }
}

/// `AssumingAllOneOp` (upstream's canonicalization pattern of the name)
pub struct AssumingAllOneOp;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for AssumingAllOneOp {
    const NAME: &'static str = "AssumingAllOneOp";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingAllOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let [v] = b.operands(op).to_vec()[..] else { return false };
        rw.replace_op(op, &[v]);
        true
    }
}

/// `AssumingAllOfCstrBroadcastable` (upstream's canonicalization pattern of the name)
pub struct AssumingAllOfCstrBroadcastable;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for AssumingAllOfCstrBroadcastable {
    const NAME: &'static str = "AssumingAllOfCstrBroadcastable";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingAllOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let mut cstrs: Vec<OpId> = Vec::new();
        for v in b.operands(op) {
            let Some(c) = def_of::<O, shape::CstrBroadcastableOp<'a>>(b, *v) else { return false };
            if !cstrs.contains(&c) {
                cstrs.push(c);
            }
        }
        if cstrs.len() <= 1 {
            return false;
        }
        let mut shapes: Vec<(OpId, Vec<ValueId>)> = cstrs.iter().map(|c| (*c, b.operands(*c).to_vec())).collect();
        shapes.sort_by(|x, y| b.operands(y.0).len().cmp(&b.operands(x.0).len()));
        let mut erased = Vec::new();
        let mut i = 0;
        while i < shapes.len() {
            let cover = shapes[i].1.clone();
            let (keep, drop): (Vec<_>, Vec<_>) = shapes.drain(i + 1..).partition(|(_, s)| !s.iter().all(|v| cover.contains(v)));
            erased.extend(drop.into_iter().map(|(c, _)| c));
            shapes.extend(keep);
            i += 1;
        }
        if erased.is_empty() {
            return false;
        }
        let unique: Vec<ValueId> = shapes.iter().map(|(c, _)| b.result(*c, 0)).collect();
        let ty = b.value_type(b.result(op, 0)).clone();
        { let o_: &[ValueId] = &unique; replace_by(rw, op, (shape::AssumingAllOp { ..Default::default() }, shape::AssumingAllOp::state(shape::AssumingAllOpParts { inputs: o_[0..].to_vec(), inputs_ty: ty.clone(), result: ty }, Vec::new(), None))) };
        for c in erased {
            if !rw.ssa().has_uses(rw.ssa().result(c, 0)) {
                rw.erase_op(c);
            }
        }
        true
    }
}

/// `AssumingAllToCstrEqCanonicalization` (upstream's canonicalization pattern of the name)
pub struct AssumingAllToCstrEqCanonicalization;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for AssumingAllToCstrEqCanonicalization {
    const NAME: &'static str = "AssumingAllToCstrEqCanonicalization";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingAllOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let mut shapes: Vec<ValueId> = Vec::new();
        for w in b.operands(op) {
            let Some(e) = def_of::<O, shape::CstrEqOp<'a>>(b, *w) else { return false };
            let these = b.operands(e);
            let disjoint = !these.iter().any(|s| shapes.contains(s));
            if !shapes.is_empty() && !these.is_empty() && disjoint {
                return false;
            }
            shapes.extend(these.iter().copied());
        }
        let ty = b.value_type(b.result(op, 0)).clone();
        { let o_: &[ValueId] = &shapes; { let new__ = (shape::CstrEqOp { ..Default::default() }, shape::CstrEqOp::state(shape::CstrEqOpParts { shapes: o_[0..].to_vec(), shapes_ty: types(rw.ssa(), &o_[0..]), result: ty }, Vec::new(), None)); replace_by(rw, op, new__) } };
        true
    }
}

/// `RemoveDuplicateAssumingAll` (upstream's canonicalization pattern of the name)
pub struct RemoveDuplicateAssumingAll;

impl<'a, O: ShapeRegistry<'a>> Pattern<'a, O> for RemoveDuplicateAssumingAll {
    const NAME: &'static str = "RemoveDuplicateAssumingAll";

    fn matches(op: &O) -> bool {
        Contains::<shape::AssumingAllOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        remove_duplicate_operands(rw, op)
    }
}
