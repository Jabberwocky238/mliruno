//! `ArithIntegerOverflowFlagsInterface`

use super::*;

/// Access to op integer overflow flags.
///
pub trait ArithIntegerOverflowFlagsInterface<'a>: Op<'a> {
    /// Returns an IntegerOverflowFlagsAttr attribute for the operation
    fn get_overflow_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a>;

    /// Returns whether the operation has the No Unsigned Wrap keyword
    fn has_no_unsigned_wrap<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Returns whether the operation has the No Signed Wrap keyword
    fn has_no_signed_wrap<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Returns the name of the IntegerOverflowFlagsAttr attribute
    ///                          for the operation
    fn get_integer_overflow_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;
}
