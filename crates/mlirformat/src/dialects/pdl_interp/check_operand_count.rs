#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_operand_count`: Check the number of operands of an `Operation`
///
/// `pdl_interp.check_operand_count` operations compare the number of operands
/// of a given operation value with a constant. The comparison is either exact
/// or at_least, with the latter used to compare against a minimum number of
/// expected operands. On success, this operation branches to the true
/// destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// // Check for exact equality.
/// pdl_interp.check_operand_count of %op is 2 -> ^matchDest, ^failureDest
///
/// // Check for at least N operands.
/// pdl_interp.check_operand_count of %op is at_least 2 -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.check_operand_count", format = "`of` $inputOp `is` (`at_least` $compareAtLeast^)? $count attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("count" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }, "compareAtLeast" = C::Unit))]
pub struct CheckOperandCountOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
    #[attr(name = "compareAtLeast")]
    pub compare_at_least: bool,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}
