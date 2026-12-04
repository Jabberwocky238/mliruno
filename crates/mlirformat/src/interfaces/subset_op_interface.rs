//! `SubsetOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/SubsetOpInterface.td` defines it.

/// This interface can be implemented by ops that operate on tensor subsets. A
/// "subset" is a part of a tensor. This interface describes the subset that
/// an implementing op operates on. Only the specified subset may be accessed by
/// the op.
///
/// Subset ops come in two flavours and ops that implement the
/// `SubsetOpInterface` must also implement one of the respective interfaces.
/// - Insertion flavor: Ops that insert a source value into a destination
///   tensor at the specified subset. Such ops return an updated destination
///   tensor and usually implement the `DestinationStyleOpInterface`. Insertion
///   ops must implement the `SubsetInsertionOpInterface`.
/// - Extraction flavor: Ops that extract at a subset. Extraction ops must
///   implement the `SubsetExtractionOpInterface`.
///
/// How the subset is specified is up to the implementing op. E.g.:
/// - `tensor.extract_slice/insert_slice` describe the subset as a
///   hyperrectangular slice.
/// - `tensor.gather/scatter` describe the subset as list of indices. (Not
///   implemented yet.)
///
pub trait SubsetOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Return "true" if this op and the given candidate subset op operate on
    /// equivalent subsets. Return "false" if the two subsets are disjoint
    /// or cannot be proven to be equivalent.
    ///
    /// This interface method does not have to be implemented if
    /// `getAccessedHyperrectangularSlice` is implemented.
    ///
    fn operates_on_equivalent_subset(&self, cx: &C::Ir<'a>, op: OpId, candidate: OpId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// Return "true" if this op and the given candidate subset op operate on
    /// disjoint subsets. Return "false" if the two subsets are equivalent,
    /// overlapping or cannot be proven to be disjoint.
    ///
    /// This interface method does not have to be implemented if
    /// `getAccessedHyperrectangularSlice` is implemented.
    ///
    fn operates_on_disjoint_subset(&self, cx: &C::Ir<'a>, op: OpId, candidate: OpId, equivalence_fn: &dyn Fn(ValueId, ValueId) -> bool) -> bool;

    /// If this op operates on a hyperrectangular subset, return a
    /// description of the subset in terms of offsets, sizes and strides.
    /// Otherwise, return "failure".
    ///
    /// This interface method is a convenience method for the most common case
    /// of hyperrectangular subset ops. It is optional. If it is implemented,
    /// `operatesOnEquivalentSubset` and `operatesOnDisjointSubset` do not
    /// have to be implemented.
    ///
    fn get_accessed_hyperrectangular_slice(&self, cx: &C::Ir<'a>, op: OpId) -> Result<HyperrectangularSlice, Error>;
}

impl<C: Context> Interface for dyn SubsetOpInterface<'static, C> {
    type Dyn<'a> = dyn SubsetOpInterface<'a, C> + 'a;
}
