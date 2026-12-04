//! `InParallelOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ParallelCombiningOpInterface.td` defines it.

/// An in parallel op is an op with a region.
///
/// This is useful as a terminator to parallel operations that iterate over
/// some set and return tensors while avoiding tight coupling between the
/// iterating op, the combining op and the individual subtensor producing ops.
///
pub trait InParallelOpInterface<'a>: Op<'a> {
    /// Return `idx`^th result of the parent operation.
    ///
    fn get_parent_result<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: i64) -> ValueId;

    /// Return the contained ops that yield subvalues that this op combines to
    /// yield to its parent.
    ///
    fn get_yielding_ops<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<OpId>;
}
