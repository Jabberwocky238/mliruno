#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.class`: Represents a C++ class definition, encapsulating fields and methods.
///
/// The `emitc.class` operation defines a C++ class, acting as a container
/// for its data fields (`emitc.field`) and methods (`emitc.func`).
/// It creates a distinct scope, isolating its contents from the surrounding
/// MLIR region, similar to how C++ classes encapsulate their internals.
///
/// Example:
///
/// ```mlir
/// emitc.class @modelClass {
///   emitc.field @fieldName0 : !emitc.array<1xf32> = {emitc.opaque = "input_tensor"}
///   emitc.func @execute() {
///     %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
///     %1 = get_field @fieldName0 : !emitc.array<1xf32>
///     %2 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
///     return
///   }
/// }
/// // Class with a final specifer
/// emitc.class final @modelClass {
///   emitc.field @fieldName0 : !emitc.array<1xf32> = {emitc.opaque = "input_tensor"}
///   emitc.func @execute() {
///     %0 = "emitc.constant"() <{value = 0 : index}> : () -> !emitc.size_t
///     %1 = get_field @fieldName0 : !emitc.array<1xf32>
///     %2 = subscript %1[%0] : (!emitc.array<1xf32>, !emitc.size_t) -> !emitc.lvalue<f32>
///     return
///   }
/// }
/// ```
#[mlir::op("emitc.class", format = "($class_type^)? (`final` $final_specifier^)? $sym_name attr-dict-with-keyword $body", traits(AutomaticAllocationScope, HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, SingleBlock, SymbolTable), ods("sym_name" = C::Str, "final_specifier" = C::Unit, "class_type" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[0, 1, 2]) }))]
pub struct ClassOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub final_specifier: bool,
    #[attr(int = "i32", default = "0")]
    pub class_type: Option<ClassType>,
    pub body: RegionId,
}
