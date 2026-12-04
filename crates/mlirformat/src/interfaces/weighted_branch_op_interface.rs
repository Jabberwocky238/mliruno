//! `WeightedBranchOpInterface`

use super::*;

/// This interface provides weight information for branching terminator
/// operations, i.e. terminator operations with successors.
///
/// This interface provides methods for getting/setting integer weights of each
/// branch. The probability of executing a branch is computed as the ratio
/// between the branch's weight and the total sum of the weights (which cannot
/// be zero). The weights are optional. If they are provided, then their number
/// must match the number of successors of the operation.
///
/// Note that the branch weight use an i32 representation but they are to be
/// interpreted as unsigned integers.
///
/// The default implementations of the methods expect the operation
/// to have an attribute of type DenseI32ArrayAttr named branch_weights.
///
pub trait WeightedBranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the branch weights
    fn get_weights(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i32>;

    /// Sets the branch weights
    fn set_weights(&mut self, weights: &[i32]);
}

impl<C: Context> Interface for dyn WeightedBranchOpInterface<'static, C> {
    type Dyn<'a> = dyn WeightedBranchOpInterface<'a, C> + 'a;
}
