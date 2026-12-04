//! `RegionBranchOpInterface`

use super::*;

/// This interface provides information for region-holding operations that
/// exhibit branching behavior between held regions. It models the control flow
/// edges between regions (and between the op and its regions), as well as the
/// data flow (value propagation) that occurs along those control flow edges.
///
/// This interface is meant to model well-defined cases of control-flow and
/// value propagation, where what occurs along control-flow edges is assumed to
/// be side-effect free.
///
/// A "region branch point" indicates the point from which a branch (edge)
/// originates. It can indicate:
/// 1. A `RegionBranchTerminatorOpInterface` terminator in any of the
///    immediately nested regions of this op.
/// 2. `RegionBranchPoint::parent()`: the branch originates from outside of the
///    op, i.e., when first executing this op.
///
/// When branching from a region branch point to a region successor, the
/// "successor operands" to be forwarded from the region branch point can be
/// specified with `getEntrySuccessorOperands` /
/// `RegionBranchTerminatorOpInterface::getSuccessorOperands`.
///
/// A "region successor" indicates the target of a branch. It can indicate:
/// 1. A region of this op.
/// 2. A parent operation, i.e., the control flow leaves/resumes after that op.
///
/// The SSA values to which successor operands are forwarded are called
/// "successor inputs".
///
/// By default, successor operands and successor block arguments/successor
/// results must have the same type. `areTypesCompatible` can be implemented to
/// allow non-equal types.
///
///
/// Note: This interface works in conjunction with
/// `RegionBranchTerminatorOpInterface`. All immediately nested block
/// terminators that model branching between regions must implement the
/// `RegionBranchTerminatorOpInterface`. Otherwise, analyses/transformations
/// may miss control flow edges and produce incorrect results. Not every block
/// terminator is necessarily a region branch terminator: e.g., in the presence
/// of unstructured control flow, a block terminator could indicate a branch to
/// a different block within the same region.
///
/// Example:
///
/// ```text
/// %r = scf.for %iv = %lb to %ub step %step iter_args(%a = %b)
///     -> tensor<5xf32> {
///   ...
///   scf.yield %c : tensor<5xf32>
/// }
/// ```
///
/// `scf.for` has one region. There are two region branch points with two
/// identical region successors:
/// * parent => op(%r), region0(%a)
/// * `scf.yield` => op(%r), region0(%a)
///
/// `%a` and %r are successor inputs. `%b` is an entry successor operand. `%c`
/// is a successor operand.
///
pub trait RegionBranchOpInterface<'a>: Op<'a> {
    /// Returns the operands of this operation that are forwarded to the
    /// successor inputs when branching to `successor`. `successor` is
    /// guaranteed to be among the successors that are returned by
    /// `getEntrySuccessorRegions`/`getSuccessorRegions(parent())`.
    ///
    /// Example: In the above example, this method returns the operand %b of the
    /// `scf.for` op, regardless of the value of `successor`. I.e., this op always
    /// forwards the same operands, regardless of whether the loop has 0 or more
    /// iterations.
    ///
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Vec<ValueId>;

    /// Returns all potential region successors when first executing the op.
    ///
    /// Unlike `getSuccessorRegions`, this method also receives the constant
    /// operands of this op (one entry per operand, "null" if the operand has
    /// no/unknown constant value). The implementation may use this information
    /// to filter out successors. By default, it simply dispatches to
    /// `getSuccessorRegions`.
    ///
    /// Note: The control flow does not necessarily have to enter any region of
    /// this op.
    ///
    /// Example: In the above example, this method may return two region
    /// region successors: the single region of the `scf.for` op and the
    /// `scf.for` operation (that implements this interface). If %lb, %ub, %step
    /// are constants and it can be determined the loop does not have any
    /// iterations, this method may choose to return only this operation.
    /// Similarly, if it can be determined that the loop has at least one
    /// iteration, this method may choose to return only the region of the loop.
    ///
    fn get_entry_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ>;

    /// Returns all potential region successors when branching from `point`.
    /// These are the regions that may be selected during the flow of control.
    ///
    /// When `point = RegionBranchPoint::parent()`, this method returns the
    /// region successors when entering the operation. Otherwise, this method
    /// returns the successor regions when branching from the region indicated
    /// by `point`.
    ///
    /// Example: In the above example, this method returns the region of the
    /// `scf.for` and `parent` for either region branch point. An implementation
    /// may choose to filter out region successors when it is statically known
    /// (e.g., by examining the operands of this op) that those successors are
    /// not branched to.
    ///
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: Point) -> Vec<Succ>;

    /// Returns all potential region successors when branching from any
    /// terminator in `region`.
    ///
    fn get_successor_regions_with_region<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, region: RegionId) -> Vec<Succ>;

    /// Return all successor inputs for the given region successor. If the
    /// given region successor is a region, then the returned values are block
    /// arguments. Otherwise, if the given region successor is an operation,
    /// the returned values are op results.
    ///
    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Vec<ValueId>;

    /// Returns all potential branching points (predecessors) for a given
    /// region successor.
    ///
    fn get_predecessors<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Vec<Point>;

    /// Returns all potential values across all (predecessors) for a given successor
    /// input, modeled by its index (its position in the list of values).
    ///
    fn get_predecessor_values<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ, index: i32) -> Vec<ValueId>;

    /// Populates `invocationBounds` with the minimum and maximum number of
    /// times this operation will invoke the attached regions (assuming the
    /// regions yield normally, i.e. do not abort or invoke an infinite loop).
    /// The minimum number of invocations is at least 0. If the maximum number
    /// of invocations cannot be statically determined, then it will be set to
    /// `InvocationBounds::getUnknown()`.
    ///
    /// This method also passes along the constant operands of this op.
    /// `operands` contains an entry for every operand of this op, with a null
    /// attribute if the operand has no constant value.
    ///
    /// This method may be called speculatively on operations where the provided
    /// operands are not necessarily the same as the operation's current
    /// operands. This may occur in analyses that wish to determine "what would
    /// be the region invocations if these were the operands?"
    ///
    fn get_region_invocation_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds>;

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool;
}
