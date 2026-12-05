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
    fn get_entry_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<Succ> {
        let _ = operands;
        self.get_successor_regions(ssa, op, Point::Parent)
    }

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
    fn get_successor_regions_with_region<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, region: RegionId) -> Vec<Succ> {
        // the successors of each block's last op of `region` (its terminators)
        let mut out = Vec::new();
        for t in ssa.blocks(region).iter().filter_map(|b| ssa.last_op(*b)) {
            for s in self.get_successor_regions(ssa, op, Point::Terminator(t)) {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        out
    }

    /// Return all successor inputs for the given region successor. If the
    /// given region successor is a region, then the returned values are block
    /// arguments. Otherwise, if the given region successor is an operation,
    /// the returned values are op results.
    ///
    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Vec<ValueId>;

    /// Returns all potential branching points (predecessors) for a given
    /// region successor.
    ///
    fn get_predecessors<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Vec<Point> {
        let mut out = Vec::new();
        if self.get_successor_regions(ssa, op, Point::Parent).contains(&successor) {
            out.push(Point::Parent);
        }
        for r in ssa.regions(op) {
            for t in ssa.blocks(*r).iter().filter_map(|b| ssa.last_op(*b)) {
                if self.get_successor_regions(ssa, op, Point::Terminator(t)).contains(&successor) {
                    out.push(Point::Terminator(t));
                }
            }
        }
        out
    }

    /// Returns all potential values across all (predecessors) for a given successor
    /// input, modeled by its index (its position in the list of values).
    ///
    fn get_predecessor_values<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: Succ, index: i32) -> Vec<ValueId> {
        // what a terminator forwards: its last operands, one per input of the successor (a
        // condition before them, as scf.condition's, is not forwarded)
        let inputs = self.get_successor_inputs(ssa, op, successor).len();
        let index = index as usize;
        let mut out = Vec::new();
        for p in self.get_predecessors(ssa, op, successor) {
            let values = match p {
                Point::Parent => self.get_entry_successor_operands(ssa, op, successor),
                Point::Terminator(t) => {
                    let ops = ssa.operands(t);
                    ops[ops.len().saturating_sub(inputs)..].to_vec()
                }
            };
            out.extend(values.get(index).copied());
        }
        out
    }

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
    fn get_region_invocation_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        let _ = operands;
        ssa.regions(op).iter().map(|_| InvocationBounds { lower: 0, upper: None }).collect()
    }

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        let _ = (ssa, op);
        lhs == rhs
    }
}

pub trait RegionBranchOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: RegionBranchOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait RegionBranchOpInterfaceOps<'a> {
    fn visit_region_branch_op_interface<V: RegionBranchOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// Which method of a region branch op `ask` calls, with its arguments
enum Ask<'x, 'a> {
    Successors(Point),
    EntryOperands(Succ),
    Inputs(Succ),
    Predecessors(Succ),
    PredecessorValues(Succ, i32),
    Bounds(&'x [Option<Attribute<'a>>]),
}

/// What that method gave
enum Answer {
    Succs(Vec<Succ>),
    Values(Vec<ValueId>),
    Points(Vec<Point>),
    Bounds(Vec<InvocationBounds>),
}

fn ask<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, q: Ask<'_, 'a>) -> Option<Answer> {
    struct Get<'s, 'x, 'a, O>(&'s SSA<'a, O>, OpId, Ask<'x, 'a>);
    impl<'a, O: crate::Registry<'a>> RegionBranchOpInterfaceVisitor<'a> for Get<'_, '_, 'a, O> {
        type Out = Answer;
        fn visit<T: RegionBranchOpInterface<'a>>(self, x: &T) -> Answer {
            let (ssa, op) = (self.0, self.1);
            match self.2 {
                Ask::Successors(p) => Answer::Succs(x.get_successor_regions(ssa, op, p)),
                Ask::EntryOperands(s) => Answer::Values(x.get_entry_successor_operands(ssa, op, s)),
                Ask::Inputs(s) => Answer::Values(x.get_successor_inputs(ssa, op, s)),
                Ask::Predecessors(s) => Answer::Points(x.get_predecessors(ssa, op, s)),
                Ask::PredecessorValues(s, i) => Answer::Values(x.get_predecessor_values(ssa, op, s, i)),
                Ask::Bounds(operands) => Answer::Bounds(x.get_region_invocation_bounds(ssa, op, operands)),
            }
        }
    }
    ssa.op(op).visit_region_branch_op_interface(Get(ssa, op, q))
}

/// Whether `op` is a region branch op
pub fn is_region_branch_op<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    struct Is;
    impl<'a> RegionBranchOpInterfaceVisitor<'a> for Is {
        type Out = ();
        fn visit<T: RegionBranchOpInterface<'a>>(self, _: &T) {}
    }
    ssa.op(op).visit_region_branch_op_interface(Is).is_some()
}

/// Where control goes from `point` of region branch op `op` (`None` when it is not one)
pub fn successor_regions<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, point: Point) -> Option<Vec<Succ>> {
    match ask(ssa, op, Ask::Successors(point))? {
        Answer::Succs(v) => Some(v),
        _ => None,
    }
}

/// What `op` passes to `successor` when control enters it
pub fn entry_successor_operands<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Option<Vec<ValueId>> {
    match ask(ssa, op, Ask::EntryOperands(successor))? {
        Answer::Values(v) => Some(v),
        _ => None,
    }
}

/// The values `successor` of `op` receives: its region's entry arguments, or `op`'s results
pub fn successor_inputs<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Option<Vec<ValueId>> {
    match ask(ssa, op, Ask::Inputs(successor))? {
        Answer::Values(v) => Some(v),
        _ => None,
    }
}

/// Where control reaches `successor` of `op` from
pub fn predecessors<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Option<Vec<Point>> {
    match ask(ssa, op, Ask::Predecessors(successor))? {
        Answer::Points(v) => Some(v),
        _ => None,
    }
}

/// The values the predecessors of `successor` pass to its input `index`
pub fn predecessor_values<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, successor: Succ, index: i32) -> Option<Vec<ValueId>> {
    match ask(ssa, op, Ask::PredecessorValues(successor, index))? {
        Answer::Values(v) => Some(v),
        _ => None,
    }
}

/// How often each region of `op` runs, `operands` the constant values of its operands
pub fn region_invocation_bounds<'a, O: crate::Registry<'a> + RegionBranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<Vec<InvocationBounds>> {
    match ask(ssa, op, Ask::Bounds(operands))? {
        Answer::Bounds(v) => Some(v),
        _ => None,
    }
}

