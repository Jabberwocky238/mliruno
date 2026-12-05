//! `tensor.collapse_shape`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, SSA};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::CollapseShapeOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::CollapseShape)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::CollapseShapeOp<'a> {
    type Patterns = (ComposeCollapseOfCollapse<TensorShapes>, (ComposeCollapseOfExpand<TensorShapes>, (CollapseWithConstant, (CollapseWithSplat, (CollapseWithFromElements, (FoldCollapseOfCastOp, ()))))));
}

/// `CollapseWithConstant` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithConstant` of a collapse)
pub struct CollapseWithConstant;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for CollapseWithConstant {
    const NAME: &'static str = "CollapseWithConstant";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_constant(rw, op)
    }
}

/// `CollapseWithSplat` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithSplat` of a collapse)
pub struct CollapseWithSplat;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for CollapseWithSplat {
    const NAME: &'static str = "CollapseWithSplat";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_splat(rw, op)
    }
}

/// `CollapseWithFromElements` (upstream's canonicalization pattern of the name)
/// (`FoldReshapeWithFromElements` of a collapse)
pub struct CollapseWithFromElements;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for CollapseWithFromElements {
    const NAME: &'static str = "CollapseWithFromElements";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        reshape_with_from_elements(rw, op)
    }
}

/// `FoldCollapseOfCastOp` (upstream's canonicalization pattern of the name)
pub struct FoldCollapseOfCastOp;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for FoldCollapseOfCastOp {
    const NAME: &'static str = "FoldCollapseOfCastOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::CollapseShapeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(cast) = foldable_cast(b, b.operand(op, 0)) else { return false };
        let src = b.operand(cast, 0);
        let Some(st) = Tn::ranked(b.value_type(src)).cloned() else { return false };
        let r = reassociation(b, op);
        let new_ty = Tn::collapsed_type(&st, &r);
        let rt = result_ty(b, op);
        if new_ty == rt {
            rw.modify(op, |b| b.set_operand(op, 0, src));
        } else {
            let parts = tensor::CollapseShapeOpParts { src, src_ty: b.value_type(src).clone(), result: new_ty };
            rw.set_before(op);
            let n = rw.put(tensor::CollapseShapeOp { reassociation: Reshape::attr(&r) }, tensor::CollapseShapeOp::state(parts, Vec::new(), None));
            replace_with_cast(rw, op, n, rt);
        }
        true
    }
}
