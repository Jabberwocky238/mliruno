#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.trunc_si`: Truncate floating point value to signed integer.      Consume a floating point value and produces a signed integer holding the value truncated toward zero.     Traps if the value is NaN, is infinity, or is outside the range of the target integer type.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.trunc_si %b : f32 to i32
/// ```
#[mlir::op("wasmssa.trunc_si", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct TruncSIOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
