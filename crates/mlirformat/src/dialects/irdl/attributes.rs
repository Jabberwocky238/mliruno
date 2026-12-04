#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `irdl.attributes`: Define the attributes of an operation
///
/// `irdl.attributes` defines the attributes of the `irdl.operation` parent
/// operation definition.
///
/// In the following example, `irdl.attributes` defines the attributes of the
/// `attr_op` operation:
///
/// ```mlir
/// irdl.dialect @example {
///
///   irdl.operation @attr_op {
///     %0 = irdl.any
///     %1 = irdl.is i64
///     irdl.attibutes {
///       "attr1" = %0,
///       "attr2" = %1
///     }
///   }
/// }
/// ```
///
/// The operation will expect an arbitrary attribute "attr1" and an
/// attribute "attr2" with value `i64`.
#[mlir::op("irdl.attributes", format = "custom<AttributesOp>($attributeValues, $attributeValueNames) attr-dict", traits(HasParent = [OperationOp]))]
pub struct AttributesOp<'a> {
    #[slot(attribute_values_ty, name = "attributeValues")]
    pub attribute_values: Vec<ValueId>,
    #[attr(name = "attributeValueNames")]
    pub attribute_value_names: Attribute<'a>,
    #[dtype(is = "!irdl.attribute")]
    pub attribute_values_ty: Type<'a>,
}
