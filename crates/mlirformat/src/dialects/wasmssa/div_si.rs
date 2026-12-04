#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.div_si`: Divide values interpreted as signed int
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.div_si %b %c : i32
/// ```
#[mlir::op("wasmssa.div_si", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct DivSIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
