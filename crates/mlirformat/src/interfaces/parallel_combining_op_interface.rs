//! `ParallelCombiningOpInterface`

use super::*;

/// A parallel combining op is an operation that models parallel contributions
/// to result tensors within the context of a parent iterating operation.
///
/// This interface is designed for operations that need to coordinate parallel
/// insertions or contributions to tensors that are being constructed across
/// multiple parallel iterations. The destination refers to a tensor value that
/// is assembled by aggregating results from parallel computations; each
/// parallel iteration may contribute a slice, element, or region to the final
/// result. No in-place mutation of tensors is implied.
///
/// One significant use case for this interface is `tensor.parallel_insert_slice`
/// which allows parallel insertion of slices that are aggregated into a
/// destination tensor. With this interface, other operations that express
/// similar parallel contributions can also be defined.
///
/// This op works within an op implementing the `InParallelOpInterface` that
/// specifies how the parallel results are combined.
///
/// Key semantics:
/// - The operation identifies destination tensors to which iterations
///   contribute through the `getUpdatedDestinations` method
/// - Each parallel iteration may produce elements or regions that are
///   incorporated into the destination tensor
/// - The parent iterating operation manages the coordination and ensures
///   proper synchronization of these contributions
///
/// Note: This interface does not verify itself, it is up to the implementing operation
/// to verify the correctness of the op.
///
pub trait ParallelCombiningOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the list of destination values this op contributes to.
    ///
    fn get_updated_destinations(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<Operand>;

    /// Returns the iterating parent for this op.
    ///
    fn get_iterating_parent(&self, cx: &C::Ir<'a>, op: OpId) -> Option<OpId>;
}

impl<C: Context> Interface for dyn ParallelCombiningOpInterface<'static, C> {
    type Dyn<'a> = dyn ParallelCombiningOpInterface<'a, C> + 'a;
}
