#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.nearest`: Round floating point value to the nearest integer, ties to even
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.nearest %b : f32
/// ```
#[mlir::op("wasmssa.nearest", format = "$src`:` type($src) attr-dict", results(result))]
pub struct NearestOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
