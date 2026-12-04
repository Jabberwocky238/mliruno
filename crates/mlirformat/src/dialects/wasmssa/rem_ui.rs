#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.rem_ui`: Calculate the remainder of dividing two integer values as an unsigned integer
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.rem_ui %b %c : i32
/// ```
#[mlir::op("wasmssa.rem_ui", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct RemUIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
