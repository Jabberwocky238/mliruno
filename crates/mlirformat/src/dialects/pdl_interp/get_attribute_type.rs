#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_attribute_type`: Get the result type of a specified `Attribute`
///
/// `pdl_interp.get_attribute_type` operations get the resulting type of a
/// specific attribute.
///
/// Example:
///
/// ```mlir
/// %type = pdl_interp.get_attribute_type of %attr
/// ```
#[mlir::op("pdl_interp.get_attribute_type", format = "`of` $value attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetAttributeTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(is = "!pdl.attribute")]
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.type")]
    pub result: Type<'a>,
}
