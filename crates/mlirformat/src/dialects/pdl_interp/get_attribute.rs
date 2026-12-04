#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_attribute`: Get a specified attribute value from an `Operation`
///
/// `pdl_interp.get_attribute` operations try to get a specific attribute from
/// an operation. If the operation does not have that attribute, a null value is
/// returned.
///
/// Example:
///
/// ```mlir
/// %attr = pdl_interp.get_attribute "attr" of %op
/// ```
#[mlir::op("pdl_interp.get_attribute", format = "$name `of` $inputOp attr-dict", results(attribute), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("name" = C::Str))]
pub struct GetAttributeOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    pub name: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    #[dtype(is = "!pdl.attribute")]
    pub attribute: Type<'a>,
}
