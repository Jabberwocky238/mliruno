#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.div`: Division between floating point values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.div %b %c : f32
/// ```
#[mlir::op("wasmssa.div", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct DivOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
