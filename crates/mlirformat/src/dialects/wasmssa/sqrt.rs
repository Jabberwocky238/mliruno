#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.sqrt`: Floating point square root
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.sqrt %b : f32
/// ```
#[mlir::op("wasmssa.sqrt", format = "$src`:` type($src) attr-dict", results(result))]
pub struct SqrtOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
