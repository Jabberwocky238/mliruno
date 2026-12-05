//! `tensor.parallel_insert_slice`: its canonicalization patterns (upstream `TensorOps.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::tensor;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: TensorRegistry<'a>> Canonicalize<'a, O> for tensor::ParallelInsertSliceOp<'a> {
    type Patterns = (ParallelInsertSliceConstantArguments, (ParallelInsertSliceOpCastFolder, (ParallelInsertSliceOpSourceCastInserter, ())));
}

/// `ParallelInsertSliceConstantArguments` (upstream's canonicalization pattern of the name)
/// (`OpWithOffsetSizesAndStridesConstantArgumentFolder` of a parallel insert)
pub struct ParallelInsertSliceConstantArguments;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ParallelInsertSliceConstantArguments {
    const NAME: &'static str = "ParallelInsertSliceConstantArguments";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ParallelInsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        constant_slice_arguments(rw, op, true)
    }
}

/// `ParallelInsertSliceOpCastFolder` (upstream's canonicalization pattern of the name)
/// (`InsertSliceOpCastFolder` of a parallel insert)
pub struct ParallelInsertSliceOpCastFolder;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ParallelInsertSliceOpCastFolder {
    const NAME: &'static str = "ParallelInsertSliceOpCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ParallelInsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        insert_slice_cast(rw, op)
    }
}

/// `ParallelInsertSliceOpSourceCastInserter` (upstream's canonicalization pattern of the name)
/// (`InsertSliceOpSourceCastInserter` of a parallel insert)
pub struct ParallelInsertSliceOpSourceCastInserter;

impl<'a, O: TensorRegistry<'a>> Pattern<'a, O> for ParallelInsertSliceOpSourceCastInserter {
    const NAME: &'static str = "ParallelInsertSliceOpSourceCastInserter";

    fn matches(op: &O) -> bool {
        Contains::<tensor::ParallelInsertSliceOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        insert_slice_source_cast(rw, op)
    }
}
