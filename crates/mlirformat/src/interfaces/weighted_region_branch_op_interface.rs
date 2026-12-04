//! `WeightedRegionBranchOpInterface`

use super::*;

/// This interface provides weight information for region operations
/// that exhibit branching behavior between held regions.
///
/// This interface provides methods for getting/setting integer weights of each
/// branch. The probability of executing a region is computed as the ratio
/// between the region branch's weight and the total sum of the weights (which
/// cannot be zero). The weights are optional. If they are provided, then their
/// number must match the number of regions held by the operation (including
/// empty regions).
///
/// The weights specify the probability of branching to a particular
/// region when first executing the operation.
/// For example, for loop-like operations with a single region
/// the weight specifies the probability of entering the loop.
///
/// Note that the branch weight use an i32 representation but they are to be
/// interpreted as unsigned integers.
///
/// The default implementations of the methods expect the operation
/// to have an attribute of type DenseI32ArrayAttr named branch_weights.
///
pub trait WeightedRegionBranchOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns the region weights
    fn get_weights(&self, cx: &C::Ir<'a>, op: OpId) -> Vec<i32>;

    /// Sets the region weights
    fn set_weights(&mut self, weights: &[i32]);
}

impl<C: Context> Interface for dyn WeightedRegionBranchOpInterface<'static, C> {
    type Dyn<'a> = dyn WeightedRegionBranchOpInterface<'a, C> + 'a;
}
