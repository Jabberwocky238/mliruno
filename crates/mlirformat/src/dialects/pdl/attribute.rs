#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.attribute`: Define an input attribute in a pattern
///
/// `pdl.attribute` operations capture named attribute edges into an operation.
/// Instances of this operation define, and partially constrain, attributes of a
/// given operation. A `pdl.attribute` may partially constrain the input by
/// specifying an expected attribute value type (via a `pdl.type` operation), or
/// a constant value for the attribute (via `val`). Only one of these may be set
/// for a given input, as the type of the constant value provides the type. When
/// defined within a `pdl.rewrite` region, the constant value must be specified.
///
/// Example:
///
/// ```mlir
/// // Define an attribute:
/// %attr = pdl.attribute
///
/// // Define an attribute with an expected type:
/// %type = pdl.type : i32
/// %attr = pdl.attribute : %type
///
/// // Define an attribute with a constant value:
/// %attr = pdl.attribute = "hello"
/// ```
#[mlir::op("pdl.attribute", format = "(`:` $valueType^)? (`=` $value^)? attr-dict-with-keyword", results(attr))]
pub struct AttributeOp<'a> {
    #[slot(value_type_ty, name = "valueType")]
    pub value_type: Vec<ValueId>,
    pub value: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.type")]
    pub value_type_ty: Type<'a>,
    #[dtype(is = "!pdl.attribute")]
    pub attr: Type<'a>,
}
