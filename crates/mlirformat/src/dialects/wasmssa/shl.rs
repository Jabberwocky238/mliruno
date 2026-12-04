#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.shl`: Consume an integer and an integer shift amount. The first     integer shall be shifted left by N bits, where N is the value of the second     integer.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.shl %b by %c bits : i64
/// ```
#[mlir::op("wasmssa.shl", format = "$val `by` $bits `bits` `:` type($val) attr-dict", results(result))]
pub struct ShLOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}
