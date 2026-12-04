#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.ceil`: Ceil rounding of floating point value
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.ceil %b : f32
/// ```
#[mlir::op("wasmssa.ceil", format = "$src`:` type($src) attr-dict", results(result))]
pub struct CeilOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
