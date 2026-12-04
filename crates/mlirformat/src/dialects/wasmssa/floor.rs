#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.floor`: Floor rounding of floating point value
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.floor %b : f32
/// ```
#[mlir::op("wasmssa.floor", format = "$src`:` type($src) attr-dict", results(result))]
pub struct FloorOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
