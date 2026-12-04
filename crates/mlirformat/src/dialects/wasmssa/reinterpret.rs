#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.reinterpret`: Reinterpret the value represented by a bit vector by       bit-casting it to another type of same representation width.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.reinterpret %b : f32 as i32
/// ```
#[mlir::op("wasmssa.reinterpret", format = "$input `:` type($input) `as` type($result) attr-dict", results(result))]
pub struct ReinterpretOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}
