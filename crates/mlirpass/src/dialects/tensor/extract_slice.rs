//! `tensor.extract_slice`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::ExtractSliceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::ExtractSlice)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::ExtractSliceOp<'a> {
    type Patterns = (ExtractSliceConstantArguments, (ExtractSliceOpCastFolder, ()));
}

/// `ExtractSliceConstantArguments` (upstream's canonicalization pattern of the name)
/// (`OpWithOffsetSizesAndStridesConstantArgumentFolder` of an extract)
pub struct ExtractSliceConstantArguments;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExtractSliceConstantArguments {
    const NAME: &'static str = "ExtractSliceConstantArguments";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_slice_arguments(rw, op, false)
    }
}

/// `ExtractSliceOpCastFolder` (upstream's canonicalization pattern of the name)
pub struct ExtractSliceOpCastFolder;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ExtractSliceOpCastFolder {
    const NAME: &'static str = "ExtractSliceOpCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ExtractSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if b.operands(op).iter().any(|v| is_const_index(b, *v)) {
            return false;
        }
        let Some(cast) = foldable_cast(b, b.operand(op, 0)) else { return false };
        let src = b.operand(cast, 0);
        let Some(lists) = slice_lists(b, op) else { return false };
        if !ofr_in_bounds(&b.value_type(src).dims().unwrap_or_default(), &lists[0], &lists[1], &lists[2]) {
            return false;
        }
        rw.modify(op, |b| b.set_operand(op, 0, src));
        true
    }
}
