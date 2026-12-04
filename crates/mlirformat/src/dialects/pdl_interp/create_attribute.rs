#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_attribute`: Create an interpreter handle to a constant `Attribute`
///
/// `pdl_interp.create_attribute` operations generate a handle within the
/// interpreter for a specific constant attribute value.
///
/// Example:
///
/// ```mlir
/// %attr = pdl_interp.create_attribute 10 : i64
/// ```
#[mlir::op("pdl_interp.create_attribute", format = "$value attr-dict-with-keyword", results(attribute), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CreateAttributeOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!pdl.attribute")]
    pub attribute: Type<'a>,
}
