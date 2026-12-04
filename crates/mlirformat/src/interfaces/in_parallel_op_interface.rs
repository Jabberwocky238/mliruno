//! `InParallelOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ParallelCombiningOpInterface.td` defines it.

/// An in parallel op is an op with a region.
///
/// This is useful as a terminator to parallel operations that iterate over
/// some set and return tensors while avoiding tight coupling between the
/// iterating op, the combining op and the individual subtensor producing ops.
///
pub trait InParallelOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return `idx`^th result of the parent operation.
    ///
    fn get_parent_result(&self, cx: &C::Ir<'a>, op: OpId, idx: i64) -> ValueId;

    /// Return the contained ops that yield subvalues that this op combines to
    /// yield to its parent.
    ///
    fn get_yielding_ops(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<OpId>;
}

impl<C: Context> Interface for dyn InParallelOpInterface<'static, C> {
    type Dyn<'a> = dyn InParallelOpInterface<'a, C> + 'a;
}
