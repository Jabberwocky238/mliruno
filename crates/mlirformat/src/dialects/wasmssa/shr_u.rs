#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.shr_u`: Logical right shift.      Consume an integer, and an integer shift amount. The first     integer shall be shifted right by N bits, where N is the value of the     second integer.      Vacated bits on the left shall be filled with zeroes.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.shr_u %b by %c bits : i64
/// ```
#[mlir::op("wasmssa.shr_u", format = "$val `by` $bits `bits` `:` type($val) attr-dict", results(result))]
pub struct ShRUOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}
