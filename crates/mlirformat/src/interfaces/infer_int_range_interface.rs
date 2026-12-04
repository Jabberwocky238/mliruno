//! `InferIntRangeInterface`

use super::*;

// As upstream's `mlir/Interfaces/InferIntRangeInterface.td` defines it.

/// Allows operations to participate in range analysis for scalar integer values by
/// providing a methods that allows them to specify lower and upper bounds on their
/// result(s) given lower and upper bounds on their input(s) if known.
///
pub trait InferIntRangeInterface<'a, C: Context>: OpInterface<'a> {
    ///  Infer the bounds on the results of this op given the bounds on its arguments.
    ///  For each result value or block argument (that isn't a branch argument,
    ///  since the dataflow analysis handles those case), the method should call
    ///  `setValueRange` with that `Value` as an argument. When implemented,
    ///  `setValueRange` should be called on all result values for the operation.
    ///  When operations take non-integer inputs, the
    /// `inferResultRangesFromOptional` method should be implemented instead.
    ///
    ///  When called on an op that also implements the RegionBranchOpInterface
    ///  or BranchOpInterface, this method should not attempt to infer the values
    ///  of the branch results, as this will be handled by the analyses that use
    ///  this interface.
    ///
    ///  This function will only be called when at least one result of the op is a
    ///  scalar integer value or the op has a region.
    ///
    fn infer_result_ranges(&self, cx: &C::Ir<'a>, op: OpId, arg_ranges: &[ConstantIntRanges], set_result_ranges: &mut dyn FnMut(ValueId, ConstantIntRanges));

    /// Infer the bounds on the results of this op given the lattice representation
    /// of the bounds for its arguments. For each result value or block argument
    /// (that isn't a branch argument, since the dataflow analysis handles
    /// those case), the method should call `setValueRange` with that `Value`
    /// as an argument. When implemented, `setValueRange` should be called on
    /// all result values for the operation.
    ///
    /// This method allows for more precise implementations when operations
    /// want to reason about inputs which may be undefined during the analysis.
    ///
    fn infer_result_ranges_from_optional(&self, cx: &C::Ir<'a>, op: OpId, arg_ranges: &[IntegerValueRange], set_result_ranges: &mut dyn FnMut(ValueId, IntegerValueRange));
}

impl<C: Context> Interface for dyn InferIntRangeInterface<'static, C> {
    type Dyn<'a> = dyn InferIntRangeInterface<'a, C> + 'a;
}
