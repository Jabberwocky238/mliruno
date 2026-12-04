#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.and`: Compute the bitwise AND between two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.and %b %c : i32
/// ```
#[mlir::op("wasmssa.and", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct AndOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
