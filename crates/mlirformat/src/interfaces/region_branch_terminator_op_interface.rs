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
pub trait RegionBranchTerminatorOpInterface<'a>: Op<'a> {
    /// Returns a mutable range of operands that are semantically "returned" by
    /// passing them to the region successor indicated by `point`.
    ///
    fn get_mutable_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: Succ) -> Vec<Operand>;

    /// Returns all potential region successors that are branched to after this
    /// terminator based on the given constant operands.
    ///
    /// This method also receives the constant operands of this op (one entry
    /// per operand, "null" if the operand has no/unknown constant value). The
    /// implementation may use this information to filter out successors.
    /// By default, it simply dispatches to the parent
    /// `RegionBranchOpInterface`'s `getSuccessorRegions` implementation.
    ///
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;
}
