#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.global_get`: Returns the value of the global passed as argument.
///
/// Retrieves the value of the global passed as argument and stores it in a
/// variable
///
/// Example:
///
/// ```mlir
/// // Gets the value of `@global_0` and stores its value in %a
/// %a = wasmssa.global_get @global_0 : i32
/// ```
#[mlir::op("wasmssa.global_get", format = "$global attr-dict `:` type($global_val)", results(global_val), traits(ConstantExprOpTrait), ods("global" = C::FlatSymbolRef))]
pub struct GlobalGetOp<'a> {
    pub global: Attribute<'a>,
    pub global_val: Type<'a>,
}
