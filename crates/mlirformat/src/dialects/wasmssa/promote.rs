#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.promote`: Get f64 representation of a f32 value.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.promote %b : f32 to f64
/// ```
#[mlir::op("wasmssa.promote", format = "$input `:` type($input) `to` type($result) attr-dict", results(result))]
pub struct PromoteOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
