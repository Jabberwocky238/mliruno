#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.shr_s`: Arithmetic right shift.      Consume an integer and an integer shift amount. The first     integer shall be shifted right by N bits, where N is the value of the     second integer.      Vacated bits on the left shall be filled with the sign bit.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.shr_s %b by %c bits : i64
/// ```
#[mlir::op("wasmssa.shr_s", format = "$val `by` $bits `bits` `:` type($val) attr-dict", results(result))]
pub struct ShRSOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}
