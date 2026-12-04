#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.mul`: Multiply two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.mul %b %c : i32
/// ```
#[mlir::op("wasmssa.mul", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct MulOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
