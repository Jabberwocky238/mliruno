#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_result`: Get a specified result from an `Operation`
///
/// `pdl_interp.get_result` operations try to get a specific result from an
/// operation. If the operation does not have a result for the given index, a
/// null value is returned.
///
/// Example:
///
/// ```mlir
/// %result = pdl_interp.get_result 1 of %op
/// ```
#[mlir::op("pdl_interp.get_result", format = "$index `of` $inputOp attr-dict", results(value), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("index" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct GetResultOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub value: Type<'a>,
}
