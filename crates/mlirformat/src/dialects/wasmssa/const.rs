#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.const`: Operator that represents a constant value
///
/// Defines a constant value.
///
/// Example:
///
/// ```mlir
/// // Example of integer constant
/// %a = wasmssa.const 1 : i32
///
/// // Example of floating point constant
/// %b = wasmssa.const 9.000000e+00 : f64
/// ```
#[mlir::op("wasmssa.const", format = "$value attr-dict", results(result), traits(ConstantExprOpTrait))]
pub struct ConstOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value)]
    pub result: Type<'a>,
}
