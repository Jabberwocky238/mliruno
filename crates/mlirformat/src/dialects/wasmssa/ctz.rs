#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.ctz`: Count trailing zeroes of an integer
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.ctz %b : i32
/// ```
#[mlir::op("wasmssa.ctz", format = "$src`:` type($src) attr-dict", results(result))]
pub struct CtzOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
