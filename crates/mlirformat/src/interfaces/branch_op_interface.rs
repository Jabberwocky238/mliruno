//! `BranchOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/ControlFlowInterfaces.td` defines it.

/// This interface provides information for branching terminator operations,
/// i.e. terminator operations with successors.
///
/// This interface is meant to model well-defined cases of control-flow of
/// value propagation, where what occurs along control-flow edges is assumed to
/// be side-effect free. For example, corresponding successor operands and
/// successor block arguments may have different types. In such cases,
/// `areTypesCompatible` can be implemented to compare types along control-flow
/// edges. By default, type equality is used.
///
pub trait BranchOpInterface<'a>: Op<'a> {
    /// Returns the operands that correspond to the arguments of the successor
    /// at the given index. It consists of a number of operands that are
    /// internally produced by the operation, followed by a range of operands
    /// that are forwarded. An example operation making use of produced
    /// operands would be:
    ///
    /// ```mlir
    /// invoke %function(%0)
    ///     label ^success ^error(%1 : i32)
    ///
    /// ^error(%e: !error, %arg0: i32):
    ///     ...
    /// ```
    ///
    /// The operand that would map to the `^error`s `%e` operand is produced
    /// by the `invoke` operation, while `%1` is a forwarded operand that maps
    /// to `%arg0` in the successor.
    ///
    /// Produced operands always map to the first few block arguments of the
    /// successor, followed by the forwarded operands. Mapping them in any
    /// other order is not supported by the interface.
    ///
    /// By having the forwarded operands last allows users of the interface
    /// to append more forwarded operands to the branch operation without
    /// interfering with other successor operands.
    ///
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, index: u32) -> SuccessorOperands<'a>;

    /// Returns the `BlockArgument` corresponding to operand `operandIndex` in
    /// some successor, or std::nullopt if `operandIndex` isn't a successor operand
    /// index.
    ///
    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operand_index: u32) -> Option<ValueId>;

    /// Returns the successor that would be chosen with the given constant
    /// operands. Returns nullptr if a single successor could not be chosen.
    ///
    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId>;

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool;
}

/// What looks at an op of `BranchOpInterface`, whichever op it is (the enum layer's dispatch, by
/// `match`: [`BranchOpInterfaceOps`])
pub trait BranchOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: BranchOpInterface<'a>>(self, op: &T) -> Self::Out;
}

/// `BranchOpInterface` on an op set: the visitor on the op when its op implements the interface
/// (`#[mlir::dialect]` and `#[mlir::registry]` write it from the dialects' `interfaces = [..]`)
pub trait BranchOpInterfaceOps<'a> {
    fn visit_branch_op_interface<V: BranchOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// Whether `op` implements `BranchOpInterface`
pub fn is_branch_op<'a, O: crate::Registry<'a> + BranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    struct Is;
    impl<'a> BranchOpInterfaceVisitor<'a> for Is {
        type Out = ();
        fn visit<T: BranchOpInterface<'a>>(self, _: &T) {}
    }
    ssa.op(op).visit_branch_op_interface(Is).is_some()
}

/// The operands of branch `op` forwarded to its successor `index` (`getSuccessorOperands`);
/// `None` when `op` does not implement `BranchOpInterface`
pub fn successor_operands<'a, O: crate::Registry<'a> + BranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, index: u32) -> Option<SuccessorOperands<'a>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId, u32);
    impl<'a, O: crate::Registry<'a>> BranchOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = SuccessorOperands<'a>;
        fn visit<T: BranchOpInterface<'a>>(self, x: &T) -> SuccessorOperands<'a> {
            x.get_successor_operands(self.0, self.1, self.2)
        }
    }
    ssa.op(op).visit_branch_op_interface(Get(ssa, op, index))
}

/// The successor branch `op` takes with constant operands `operands` (`getSuccessorForOperands`)
pub fn successor_for_operands<'a, O: crate::Registry<'a> + BranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
    struct Get<'s, 'o, 'a, O>(&'s SSA<'a, O>, OpId, &'o [Option<Attribute<'a>>]);
    impl<'a, O: crate::Registry<'a>> BranchOpInterfaceVisitor<'a> for Get<'_, '_, 'a, O> {
        type Out = Option<BlockId>;
        fn visit<T: BranchOpInterface<'a>>(self, x: &T) -> Option<BlockId> {
            x.get_successor_for_operands(self.0, self.1, self.2)
        }
    }
    ssa.op(op).visit_branch_op_interface(Get(ssa, op, operands)).flatten()
}

/// What a branch forwards to a successor that takes operand group `g` whole
pub fn group_successor<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, g: usize) -> SuccessorOperands<'a> {
    SuccessorOperands { produced: 0, operands: ssa.group_range(op, mlircontext::Part::Operands, g), group: g, split: None }
}

/// What a switch forwards to case `k`: the `k`th slice of operand group `g`, the slices' sizes
/// held in property `split` (`segments`)
pub fn case_successor<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, g: usize, segments: &Attribute<'_>, split: &'static str, k: usize) -> SuccessorOperands<'a> {
    let parts: Vec<usize> = segments.dense_values().unwrap_or_default().into_iter().map(|n: i64| n as usize).collect();
    let start = ssa.group_range(op, mlircontext::Part::Operands, g).start + parts.iter().take(k).sum::<usize>();
    let len = parts.get(k).copied().unwrap_or(0);
    SuccessorOperands { produced: 0, operands: start..start + len, group: g, split: Some((Str::Borrowed(split), k)) }
}

/// The argument of a successor of branch `op` that its operand `operand` goes to
/// (`getSuccessorBlockArgument`, as upstream's default)
pub fn successor_block_argument<'a, T: BranchOpInterface<'a> + ?Sized, O: crate::Registry<'a>>(t: &T, ssa: &SSA<'a, O>, op: OpId, operand: u32) -> Option<ValueId> {
    let operand = operand as usize;
    ssa.successors(op).iter().enumerate().find_map(|(i, blk)| {
        let s = t.get_successor_operands(ssa, op, i as u32);
        s.operands.contains(&operand).then(|| ssa.args(*blk).get(s.produced + operand - s.operands.start).copied()).flatten()
    })
}

/// The integer a constant selector operand holds (a bool as 0 / 1)
pub fn selector_of(a: &Option<Attribute<'_>>) -> Option<i128> {
    match a.as_ref()? {
        Attribute::Bool(b) => Some(i128::from(*b)),
        a => mlircontext::Const::try_from(a).ok()?.as_int().map(|i| i.signed()),
    }
}
