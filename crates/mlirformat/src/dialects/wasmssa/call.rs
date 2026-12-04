#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.call`: Calling a Wasm function
///
/// Emits a call to a defined function
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.call @func_0 : () -> i32
/// ```
#[mlir::op("wasmssa.call", format = "$callee (`(`$operands^`)`)? attr-dict `:` functional-type($operands, $results)", results(results), ods("callee" = C::FlatSymbolRef))]
pub struct FuncCallOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
