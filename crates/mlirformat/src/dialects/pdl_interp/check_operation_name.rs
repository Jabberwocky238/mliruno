#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_operation_name`: Check the OperationName of an `Operation`
///
/// `pdl_interp.check_operation_name` operations compare the name of a given
/// operation with a known name. On success, this operation branches to the true
/// destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_operation_name of %op is "foo.op" -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.check_operation_name", format = "`of` $inputOp `is` $name attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("name" = C::Str))]
pub struct CheckOperationNameOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    pub name: Attribute<'a>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}
