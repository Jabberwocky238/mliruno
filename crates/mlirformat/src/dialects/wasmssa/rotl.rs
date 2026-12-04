#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.rotl`: Rotate left.      Consume an integer and an integer rotate. The first     integer shall be rotated left by N bits, where N is the value of the     second integer.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.rotl %b by %c bits : i64
/// ```
#[mlir::op("wasmssa.rotl", format = "$val `by` $bits `bits` `:` type($val) attr-dict", results(result))]
pub struct RotlOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}
