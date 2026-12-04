#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.neg`: Floating point negation
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.neg %b : f32
/// ```
#[mlir::op("wasmssa.neg", format = "$src`:` type($src) attr-dict", results(result))]
pub struct NegOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
