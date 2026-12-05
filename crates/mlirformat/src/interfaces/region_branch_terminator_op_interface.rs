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
    fn get_mutable_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: Succ) -> Vec<Operand> {
        let _ = point;
        (0..ssa.operands(op).len()).map(|i| (op, i)).collect()
    }

    /// Returns all potential region successors that are branched to after this
    /// terminator based on the given constant operands.
    ///
    /// This method also receives the constant operands of this op (one entry
    /// per operand, "null" if the operand has no/unknown constant value). The
    /// implementation may use this information to filter out successors.
    /// By default, it simply dispatches to the parent
    /// `RegionBranchOpInterface`'s `getSuccessorRegions` implementation.
    ///
    /// mlirformat: `None` (the default) for every successor the parent op gives this terminator
    /// (upstream's default, the parent's `getSuccessorRegions` of it)
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<Vec<Succ>> {
        let _ = (ssa, op, operands);
        None
    }
}

pub trait RegionBranchTerminatorOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: RegionBranchTerminatorOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait RegionBranchTerminatorOpInterfaceOps<'a> {
    fn visit_region_branch_terminator_op_interface<V: RegionBranchTerminatorOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The operands terminator `op` forwards to `successor` (`None` when it is not a region branch
/// terminator)
pub fn terminator_successor_operands<'a, O: crate::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, successor: Succ) -> Option<Vec<Operand>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId, Succ);
    impl<'a, O: crate::Registry<'a>> RegionBranchTerminatorOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = Vec<Operand>;
        fn visit<T: RegionBranchTerminatorOpInterface<'a>>(self, x: &T) -> Vec<Operand> {
            x.get_mutable_successor_operands(self.0, self.1, self.2)
        }
    }
    ssa.op(op).visit_region_branch_terminator_op_interface(Get(ssa, op, successor))
}

/// Whether `op` is a region branch terminator
pub fn is_region_branch_terminator<'a, O: crate::Registry<'a> + RegionBranchTerminatorOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    struct Is;
    impl<'a> RegionBranchTerminatorOpInterfaceVisitor<'a> for Is {
        type Out = ();
        fn visit<T: RegionBranchTerminatorOpInterface<'a>>(self, _: &T) {}
    }
    ssa.op(op).visit_region_branch_terminator_op_interface(Is).is_some()
}

