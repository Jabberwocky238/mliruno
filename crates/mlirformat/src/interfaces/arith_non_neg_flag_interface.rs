//! `ArithNonNegFlagInterface`

use super::*;

/// Access to op non-negative (nneg) flag.
///
pub trait ArithNonNegFlagInterface<'a>: Op<'a> {
    /// Returns whether the operation has the nneg flag set
    fn get_non_neg<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool;

    /// Set the nneg flag for the operation
    fn set_non_neg(&mut self, non_neg: bool);

    /// Returns the name of the NonNeg flag attribute for
    ///                          the operation
    fn get_non_neg_flag_attr_name<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> String;
}
