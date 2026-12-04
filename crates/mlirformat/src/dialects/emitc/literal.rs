#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.literal`: Literal operation
///
/// The `emitc.literal` operation produces an SSA value equal to some constant
/// specified by an attribute.
///
/// Example:
///
/// ```mlir
/// %p0 = emitc.literal "M_PI" : f32
/// %1 = "emitc.add" (%arg0, %p0) : (f32, f32) -> f32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// float v2 = v1 + M_PI;
/// ```
#[mlir::op("emitc.literal", format = "$value attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("value" = C::Str))]
pub struct LiteralOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}
