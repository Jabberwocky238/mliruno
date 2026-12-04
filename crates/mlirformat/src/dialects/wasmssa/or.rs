#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.or`: Compute the bitwise OR of two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.or %b %c : i32
/// ```
#[mlir::op("wasmssa.or", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct OrOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
