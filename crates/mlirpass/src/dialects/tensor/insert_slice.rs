//! `tensor.insert_slice`: its fold and canonicalization patterns (upstream `TensorOps.cpp`)

use mlircontext::{Contains, OpId, SSA};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Fold<'a, O> for tensor::InsertSliceOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Folder { b: ssa, op, c }.fold(TensorFold::InsertSlice)
    }
}

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::InsertSliceOp<'a> {
    type Patterns = (InsertSliceConstantArguments, (InsertSliceOpCastFolder, (InsertSliceOpSourceCastInserter, ())));
}

/// `InsertSliceConstantArguments` (upstream's canonicalization pattern of the name)
/// (`OpWithOffsetSizesAndStridesConstantArgumentFolder` of an insert)
pub struct InsertSliceConstantArguments;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for InsertSliceConstantArguments {
    const NAME: &'static str = "InsertSliceConstantArguments";

    fn matches(op: &O) -> bool {
        Contains::<tensor::InsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_slice_arguments(rw, op, true)
    }
}

/// `InsertSliceOpCastFolder` (upstream's canonicalization pattern of the name)
pub struct InsertSliceOpCastFolder;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for InsertSliceOpCastFolder {
    const NAME: &'static str = "InsertSliceOpCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<tensor::InsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        insert_slice_cast(rw, op)
    }
}

/// `InsertSliceOpSourceCastInserter` (upstream's canonicalization pattern of the name)
pub struct InsertSliceOpSourceCastInserter;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for InsertSliceOpSourceCastInserter {
    const NAME: &'static str = "InsertSliceOpSourceCastInserter";

    fn matches(op: &O) -> bool {
        Contains::<tensor::InsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        insert_slice_source_cast(rw, op)
    }
}
