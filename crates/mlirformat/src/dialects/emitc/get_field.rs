#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.get_field`: Obtain access to a field within a class instance
///
/// The `emitc.get_field` operation retrieves the lvalue of a
/// named field from a given class instance.
///
/// Example:
///
/// ```mlir
/// %0 = get_field @fieldName0 : !emitc.array<1xf32>
/// ```
#[mlir::op("emitc.get_field", format = "$field_name `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasAncestor = ClassOp), effects(), ods("field_name" = C::FlatSymbolRef))]
pub struct GetFieldOp<'a> {
    pub field_name: Attribute<'a>,
    pub result: Type<'a>,
}
