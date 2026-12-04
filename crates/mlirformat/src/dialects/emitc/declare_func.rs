#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.declare_func`: An operation to declare a function
///
/// The `emitc.declare_func` operation allows to insert a function declaration for an
/// `emitc.func` at a specific position. The operation only requires the "callee"
/// of the `emitc.func` to be specified as an attribute.
///
/// Example:
///
/// ```mlir
/// emitc.declare_func @bar
/// emitc.func @foo(%arg0: i32) -> i32 {
///   %0 = emitc.call @bar(%arg0) : (i32) -> (i32)
///   emitc.return %0 : i32
/// }
///
/// emitc.func @bar(%arg0: i32) -> i32 {
///   emitc.return %arg0 : i32
/// }
/// ```
///
/// ```c++
/// // Code emitted for the operations above.
/// int32_t bar(int32_t v1);
/// int32_t foo(int32_t v1) {
///   int32_t v2 = bar(v1);
///   return v2;
/// }
///
/// int32_t bar(int32_t v1) {
///   return v1;
/// }
/// ```
#[mlir::op("emitc.declare_func", format = "$sym_name attr-dict", ods("sym_name" = C::FlatSymbolRef))]
pub struct DeclareFuncOp<'a> {
    pub sym_name: Attribute<'a>,
}
