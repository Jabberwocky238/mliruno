#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_operation_name`: Switch on the OperationName of an `Operation`
///
/// `pdl_interp.switch_operation_name` operations compare the name of a given
/// operation with a set of known names. If the value matches one of the
/// provided case values the destination for that case value is taken, otherwise
/// the default destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_operation_name of %op to ["foo.op", "bar.op"](^fooDest, ^barDest) -> ^defaultDest
/// ```
#[mlir::op("pdl_interp.switch_operation_name", format = "`of` $inputOp `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct SwitchOperationNameOp<'a> {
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
