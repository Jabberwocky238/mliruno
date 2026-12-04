//! `SelectLikeOpInterface`

use super::*;

/// This interface provides information for select-like operations, i.e.,
/// operations that forward specific operands to the output, depending on a
/// binary condition.
///
/// If the value of the condition is 1, then the `true` operand is returned,
/// and the third operand is ignored, even if it was poison.
///
/// If the value of the condition is 0, then the `false` operand is returned,
/// and the second operand is ignored, even if it was poison.
///
/// If the condition is poison, then poison is returned.
///
/// Implementing operations can also accept shaped conditions, in which case
/// the operation works element-wise.
///
pub trait SelectLikeOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the operand that would be chosen for a false condition.
    ///
    fn get_false_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the operand that would be chosen for a true condition.
    ///
    fn get_true_value(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;

    /// Returns the condition operand.
    ///
    fn get_condition(&self, cx: &C::Ir<'a>, op: OpId) -> ValueId;
}

impl<C: Context> Interface for dyn SelectLikeOpInterface<'static, C> {
    type Dyn<'a> = dyn SelectLikeOpInterface<'a, C> + 'a;
}
