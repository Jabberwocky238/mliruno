#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.demote`: Convert a f64 value to f32
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.demote %b : f64 to f32
/// ```
#[mlir::op("wasmssa.demote", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct DemoteOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
