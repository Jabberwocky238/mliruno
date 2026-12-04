#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.div_ui`: Divide values interpreted as unsigned int
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.div_ui %b %c : i32
/// ```
#[mlir::op("wasmssa.div_ui", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct DivUIOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
