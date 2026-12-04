//! `ArithNonNegFlagInterface`

use super::*;

/// Access to op non-negative (nneg) flag.
///
pub trait ArithNonNegFlagInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns whether the operation has the nneg flag set
    fn get_non_neg(&self, cx: &C::Ir<'a>, op: OpId) -> bool;

    /// Set the nneg flag for the operation
    fn set_non_neg(&mut self, non_neg: bool);

    /// Returns the name of the NonNeg flag attribute for
    ///                          the operation
    fn get_non_neg_flag_attr_name(&self, cx: &C::Ir<'a>, op: OpId) -> String;
}

impl<C: Context> Interface for dyn ArithNonNegFlagInterface<'static, C> {
    type Dyn<'a> = dyn ArithNonNegFlagInterface<'a, C> + 'a;
}
