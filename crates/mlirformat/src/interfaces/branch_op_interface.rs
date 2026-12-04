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
pub trait BranchOpInterface<'a, C: Context>: OpInterface<'a> {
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
    fn get_successor_operands(&self, cx: &C::Ir<'a>, op: OpId, index: u32) -> SuccessorOperands<'a>;

    /// Returns the `BlockArgument` corresponding to operand `operandIndex` in
    /// some successor, or std::nullopt if `operandIndex` isn't a successor operand
    /// index.
    ///
    fn get_successor_block_argument(&self, cx: &C::Ir<'a>, op: OpId, operand_index: u32) -> Option<ValueId>;

    /// Returns the successor that would be chosen with the given constant
    /// operands. Returns nullptr if a single successor could not be chosen.
    ///
    fn get_successor_for_operands(&self, cx: &C::Ir<'a>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId>;

    /// This method is called to compare types along control-flow edges. By
    /// default, the types are checked as equal.
    ///
    fn are_types_compatible(&self, cx: &C::Ir<'a>, op: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool;
}

impl<C: Context> Interface for dyn BranchOpInterface<'static, C> {
    type Dyn<'a> = dyn BranchOpInterface<'a, C> + 'a;
}
