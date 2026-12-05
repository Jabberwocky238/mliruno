//! `scf.parallel`: its canonicalization patterns (upstream `SCF.cpp`)

use mlircontext::{Contains, OpId};
use mlirformat::scf;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::ParallelOp<'a> {
    type Patterns = (ParallelOpSingleOrZeroIterationDimsFolder, (MergeNestedParallelLoops, ()));
}

/// `ParallelOpSingleOrZeroIterationDimsFolder` (upstream's canonicalization pattern of the name)
pub struct ParallelOpSingleOrZeroIterationDimsFolder;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ParallelOpSingleOrZeroIterationDimsFolder {
    const NAME: &'static str = "ParallelOpSingleOrZeroIterationDimsFolder";

    fn matches(op: &O) -> bool {
        Contains::<scf::ParallelOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        parallel_single_or_zero(rw, op)
    }
}

/// `MergeNestedParallelLoops` (upstream's canonicalization pattern of the name)
pub struct MergeNestedParallelLoops;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for MergeNestedParallelLoops {
    const NAME: &'static str = "MergeNestedParallelLoops";

    fn matches(op: &O) -> bool {
        Contains::<scf::ParallelOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        merge_nested_parallel(rw, op)
    }
}
