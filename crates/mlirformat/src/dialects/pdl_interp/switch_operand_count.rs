#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_operand_count`: Switch on the operand count of an `Operation`
///
/// `pdl_interp.switch_operand_count` operations compare the operand count of a
/// given operation with a set of potential counts. If the value matches one of
/// the provided case values the destination for that case value is taken,
/// otherwise the default destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_operand_count of %op to [10, 2] -> ^10Dest, ^2Dest, ^defaultDest
/// ```
#[mlir::op("pdl_interp.switch_operand_count", format = "`of` $inputOp `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("caseValues" = C::Elements { elem: Elem::Int(32), shape: None }))]
pub struct SwitchOperandCountOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}
