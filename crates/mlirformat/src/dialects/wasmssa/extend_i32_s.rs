#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.extend_i32_s`: Sign extend i32 to i64.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.extend_i32_s %b to i64
/// ```
#[mlir::op("wasmssa.extend_i32_s", format = "$input `to` type($result) attr-dict", results(result), kinds(operands = [K::Integer], results = [K::Integer]))]
pub struct ExtendSI32Op<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i64)]
    pub result: Type<'a>,
}
