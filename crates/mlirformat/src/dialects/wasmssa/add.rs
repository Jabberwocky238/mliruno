#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.add`: Sum two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.add %b %c : i32
/// ```
#[mlir::op("wasmssa.add", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct AddOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
