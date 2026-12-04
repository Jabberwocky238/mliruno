//! `ArithRoundingModeInterface`

use super::*;

/// Access to op rounding mode.
///
pub trait ArithRoundingModeInterface<'a>: Op<'a> {
    /// Returns a RoundingModeAttr attribute for the operation
    fn get_rounding_mode_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Attribute<'a>>;

    /// Returns the name of the RoundingModeAttr attribute for
    ///                          the operation
    fn get_rounding_mode_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;
}
