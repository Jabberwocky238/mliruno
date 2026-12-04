#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.min`: Compute the minimum of two floating point values.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.min %b %c : f32
/// ```
#[mlir::op("wasmssa.min", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct MinOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
