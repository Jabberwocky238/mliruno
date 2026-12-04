#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.convert_u`: Convert integer, interpreted as binary encoded positive value, to floating-point value.      Consume an integer and produces a floating point value containing the rounded value of the original operand. Rounding is round to nearest, tie to even.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.convert_u %b : i32 to f64
/// ```
#[mlir::op("wasmssa.convert_u", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct ConvertUOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
