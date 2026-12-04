#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.popcnt`: Population count of an integer.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.popcnt %b : i32
/// ```
#[mlir::op("wasmssa.popcnt", format = "$src`:` type($src) attr-dict", results(result))]
pub struct PopCntOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}
