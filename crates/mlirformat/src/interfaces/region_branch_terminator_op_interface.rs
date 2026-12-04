//! `RegionBranchTerminatorOpInterface`

use super::*;

/// This interface provides information for branching terminator operations
/// in the presence of a parent `RegionBranchOpInterface` implementation. It
/// acts as a marker for valid region branch points and specifies which
/// operands are passed to which region successor.
///
/// Note: If an operation does not implement the
/// `RegionBranchTerminatorOpInterface`, then that op has no region successors.
/// (However, there may be other block terminators in the same region that
/// implement the `RegionBranchTerminatorOpInterface`, so the enclosing region
/// may have region successors.)
///
pub trait RegionBranchTerminatorOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Returns a mutable range of operands that are semantically "returned" by
    /// passing them to the region successor indicated by `point`.
    ///
    fn get_mutable_successor_operands(&self, cx: &C::Ir<'a>, op: OpId, point: Succ) -> Vec<Operand>;

    /// Returns all potential region successors that are branched to after this
    /// terminator based on the given constant operands.
    ///
    /// This method also receives the constant operands of this op (one entry
    /// per operand, "null" if the operand has no/unknown constant value). The
    /// implementation may use this information to filter out successors.
    /// By default, it simply dispatches to the parent
    /// `RegionBranchOpInterface`'s `getSuccessorRegions` implementation.
    ///
    fn get_successor_regions(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;
}

impl<C: Context> Interface for dyn RegionBranchTerminatorOpInterface<'static, C> {
    type Dyn<'a> = dyn RegionBranchTerminatorOpInterface<'a, C> + 'a;
}
