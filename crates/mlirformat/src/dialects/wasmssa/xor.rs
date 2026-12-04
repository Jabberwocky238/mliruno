#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.xor`: Compute the bitwise XOR of two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.xor %b %c : i32
/// ```
#[mlir::op("wasmssa.xor", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct XOrOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
