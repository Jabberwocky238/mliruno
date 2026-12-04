#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.copysign`: Copy sign from one floating point value to the other.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.copysign %b %c : f32
/// ```
#[mlir::op("wasmssa.copysign", format = "$lhs $rhs `:` type($lhs) attr-dict", results(result))]
pub struct CopySignOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
