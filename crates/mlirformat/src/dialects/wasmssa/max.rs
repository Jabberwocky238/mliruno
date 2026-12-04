#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.max`: Compute the minimum of two floating point values.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.max %b %c : f32
/// ```
#[mlir::op("wasmssa.max", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct MaxOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
