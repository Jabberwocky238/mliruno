#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.wrap`: Cast an i64 to i32 by using a wrapping mechanism: y = x mod 2^32
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.wrap %b : i64 to i32
/// ```
#[mlir::op("wasmssa.wrap", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct WrapOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
