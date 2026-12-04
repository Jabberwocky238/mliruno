#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.eqz`: Check if the given value is equal to zero
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.eqz %b : i64 -> i32
/// ```
#[mlir::op("wasmssa.eqz", format = "$input`:` type($input) `->` type($result) attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct EqzOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
