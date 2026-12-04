#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.clz`: Count leading zeroes of an integer
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.clz %b : i32
/// ```
#[mlir::op("wasmssa.clz", format = "$src`:` type($src) attr-dict", results(result))]
pub struct ClzOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
