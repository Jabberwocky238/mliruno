#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.field`: A field within a class
///
/// The `emitc.field` operation declares a named field within an `emitc.class`
/// operation. The field's type must be an EmitC type.
///
/// Example:
///
/// ```mlir
/// // Example with an attribute:
/// emitc.field @fieldName0 : !emitc.array<1xf32>  {emitc.opaque = "another_feature"}
/// // Example with no attribute:
/// emitc.field @fieldName0 : !emitc.array<1xf32>
/// // Example with an initial value:
/// emitc.field @fieldName0 : !emitc.array<1xf32> = dense<0.0>
/// // Example with an initial value and attributes:
/// emitc.field @fieldName0 : !emitc.array<1xf32> = dense<0.0> {
///   emitc.opaque = "input_tensor"}
/// ```
#[mlir::op("emitc.field", format = "$sym_name `:` custom<EmitCFieldOpTypeAndInitialValue>($type, $initial_value) attr-dict", ods("sym_name" = C::Str, "type" = C::Type(None)))]
pub struct FieldOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
}
