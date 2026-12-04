#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.trunc`: Trunc of floating point value
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.trunc %b : f32
/// ```
#[mlir::op("wasmssa.trunc", format = "$src`:` type($src) attr-dict", results(result))]
pub struct TruncOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
