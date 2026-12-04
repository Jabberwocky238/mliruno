//! `ArithFastMathInterface`

use super::*;

// As upstream's `mlir/Dialect/Arith/IR/ArithOpsInterfaces.td` defines it.

/// Access to operation fastmath flags.
///
pub trait ArithFastMathInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a FastMathFlagsAttr attribute for the operation
    fn get_fast_math_flags_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns the name of the FastMathFlagsAttr attribute
    ///                          for the operation
    fn get_fast_math_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithFastMathInterface<'static, C> {
    type Dyn<'a> = dyn ArithFastMathInterface<'a, C> + 'a;
}
