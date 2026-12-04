#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.rem_si`: Calculate the remainder of dividing two integer values as signed integer
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.rem_si %b %c : i32
/// ```
#[mlir::op("wasmssa.rem_si", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct RemSIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
