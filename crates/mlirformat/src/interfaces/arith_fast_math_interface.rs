//! `ArithFastMathInterface`

use super::*;

// As upstream's `mlir/Dialect/Arith/IR/ArithOpsInterfaces.td` defines it.

/// Access to operation fastmath flags.
///
pub trait ArithFastMathInterface<'a>: Op<'a> {
    /// Returns a FastMathFlagsAttr attribute for the operation
    fn get_fast_math_flags_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a>;

    /// Returns the name of the FastMathFlagsAttr attribute
    ///                          for the operation
    fn get_fast_math_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;
}
