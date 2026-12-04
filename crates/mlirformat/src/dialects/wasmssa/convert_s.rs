#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.convert_s`: Convert integer interpreted as 2's complement signed value to floating-point value.      Consume an integer and produces a floating point value containing the rounded value of the original operand. Rounding is round to nearest, tie to even.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.convert_s %b : i32 to f64
/// ```
#[mlir::op("wasmssa.convert_s", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct ConvertSOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
