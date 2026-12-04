//! `ArithIntegerOverflowFlagsInterface`

use super::*;

/// Access to op integer overflow flags.
///
pub trait ArithIntegerOverflowFlagsInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns an IntegerOverflowFlagsAttr attribute for the operation
    fn get_overflow_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Returns whether the operation has the No Unsigned Wrap keyword
    fn has_no_unsigned_wrap(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns whether the operation has the No Signed Wrap keyword
    fn has_no_signed_wrap(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Returns the name of the IntegerOverflowFlagsAttr attribute
    ///                          for the operation
    fn get_integer_overflow_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithIntegerOverflowFlagsInterface<'static, C> {
    type Dyn<'a> = dyn ArithIntegerOverflowFlagsInterface<'a, C> + 'a;
}
