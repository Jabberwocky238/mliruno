//! `ArithRoundingModeInterface`

use super::*;

/// Access to op rounding mode.
///
pub trait ArithRoundingModeInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a RoundingModeAttr attribute for the operation
    fn get_rounding_mode_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Option<Attribute<'a>>;

    /// Returns the name of the RoundingModeAttr attribute for
    ///                          the operation
    fn get_rounding_mode_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithRoundingModeInterface<'static, C> {
    type Dyn<'a> = dyn ArithRoundingModeInterface<'a, C> + 'a;
}
