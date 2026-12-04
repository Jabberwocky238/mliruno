//! `SubsetInsertionOpInterface`

use super::*;

/// This interface can be implemented by ops that insert a source value into
/// a destination tensor at a specified subset. The elements in the destination
/// tensor that are overwritten by this insertion are called "subset". The
/// updated destination tensor is returned.
///
/// This interface provides helper methods for efficient bufferization of
/// subset-based tensor IR. Tensor subsets can bufferize to buffer "views"/
/// "aliases" (in contrast to one or multiple less efficient buffer allocation).
///
/// This interface is queried by One-Shot Bufferize to detect cases where a
/// seeming read-after-write is not actually a conflict because the respective
/// ops are operating on equivalent subsets. More details can be found in the
/// documentation of One-Shot Analysis (see `areNonConflictingSubsets`).
///
pub trait SubsetInsertionOpInterface<'a>: Op<'a> + SubsetOpInterface<'a> {
    /// Return the source operand. The source operand can have any type.
    ///
    fn get_source_operand<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Operand;

    /// Return the destination operand. The destination operand must be a
    /// tensor.
    ///
    /// This function does not have to be implemented for destination style
    /// ops that have exactly one "init" operand.
    ///
    fn get_destination_operand<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Operand;

    /// Return the updated destination result.
    ///
    /// This function does not have to be implemented for destination style
    /// ops.
    ///
    fn get_updated_destination<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> ValueId;

    /// Return "true" if this operation inserts into a subset that is
    /// equivalent to the subset defined by `candidate`.
    ///
    /// Two subsets are "equivalent" and "same" if they can bufferize to the
    /// same buffer views/aliases. If they are "equivalent", the tensor IR
    /// may be expressed in terms of different SSA values (but they could
    /// bufferize to MemRef SSA values that can CSE without breaking
    /// correctness). `equivalenceFn` should return "true" if the two given
    /// values are equivalent.
    ///
    /// Example:
    /// ```text
    /// // The subset of the SubsetInsertionOpInterface op %1 is equivalent to
    /// // the subset defined by %2 (but not "same"):
    /// %0 = arith.select %c, %t, %t : tensor<?xf32>
    /// %1 = tensor.insert_slice %x into %0[0][5][1]
    ///     : tensor<5xf32> into tensor<?xf32>
    /// %2 = tensor.extract_slice %t[0][5][1] : tensor<?xf32> to tensor<5xf32>
    ///
    /// // The subset of the SubsetInsertionOpInterface op %1 is equivalent to
    /// // and "same" as the subset defined by %2.
    /// %1 = tensor.insert_slice %x into %t[0][5][1]
    ///     : tensor<5xf32> into tensor<?xf32>
    /// %2 = tensor.extract_slice %t[0][5][1] : tensor<?xf32> to tensor<5xf32>
    /// ```
    ///
    /// Note: By default, this function calls
    /// `SubsetOpInterface::operatesOnEquivalentSubset`.
    ///
    fn is_equivalent_subset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, candidate: ValueId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// Return all SSA values that are needed (i.e., must be in scope) at the
    /// insertion of the builder when calling `buildSubsetExtraction`. Users
    /// of `buildSubsetExtraction` can use this helper method to find a
    /// suitable insertion point.
    ///
    /// Example: The SSA values needed to build the subset in the example of
    /// `buildSubsetExtraction` are %t1 and %pos.
    ///
    fn get_values_needed_to_build_subset_extraction<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;
}
