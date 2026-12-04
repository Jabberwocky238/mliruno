#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.sub`: Subtract two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.sub %b %c : i32
/// ```
#[mlir::op("wasmssa.sub", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct SubOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
