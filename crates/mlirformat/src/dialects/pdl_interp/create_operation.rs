#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_operation`: Create an instance of a specific `Operation`
///
/// `pdl_interp.create_operation` operations create an `Operation` instance with
/// the specified attributes, operands, and result types. See `pdl.operation`
/// for a more detailed description on the general interpretation of the arguments
/// to this operation.
///
/// Example:
///
/// ```mlir
/// // Create an instance of a `foo.op` operation.
/// %op = pdl_interp.create_operation "foo.op"(%arg0 : !pdl.value) {"attrA" = %attr0} -> (%type : !pdl.type)
///
/// // Create an instance of a `foo.op` operation that has inferred result types
/// // (using the InferTypeOpInterface).
/// %op = pdl_interp.create_operation "foo.op"(%arg0 : !pdl.value) {"attrA" = %attr0} -> <inferred>
/// ```
#[mlir::op("pdl_interp.create_operation", format = "$name (`(` $inputOperands^ `:` type($inputOperands) `)`)? `` custom<CreateOperationOpAttributes>($inputAttributes, $inputAttributeNames) custom<CreateOperationOpResults>($inputResultTypes, type($inputResultTypes), $inferredResultTypes) attr-dict", results(result_op), traits(AttrSizedOperandSegments), ods("name" = C::Str, "inferredResultTypes" = C::Unit))]
pub struct CreateOperationOp<'a> {
    #[slot(input_operands_ty, name = "inputOperands")]
    pub input_operands: Vec<ValueId>,
    #[slot(input_attributes_ty, name = "inputAttributes")]
    pub input_attributes: Vec<ValueId>,
    #[slot(input_result_types_ty, name = "inputResultTypes")]
    pub input_result_types: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "inputAttributeNames")]
    pub input_attribute_names: Attribute<'a>,
    #[attr(name = "inferredResultTypes")]
    pub inferred_result_types: bool,
    pub input_operands_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.attribute")]
    pub input_attributes_ty: Type<'a>,
    pub input_result_types_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub result_op: Type<'a>,
}
