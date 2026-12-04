//! `InferIntDivisibilityOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/InferIntDivisibilityOpInterface.td` defines it.

/// Allows operations to participate in integer divisibility analysis.
///
pub trait InferIntDivisibilityOpInterface<'a>: Op<'a> {
    /// Infer the divisibility of the results of this op given the
    /// divisibility of its arguments. For each result value, the method
    /// should call `setResultDivs` with that `Value` as an argument.
    ///
    fn infer_result_divisibility<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, arg_divs: &[IntegerDivisibility], set_result_divs: &mut dyn FnMut(ValueId, IntegerDivisibility));
}
