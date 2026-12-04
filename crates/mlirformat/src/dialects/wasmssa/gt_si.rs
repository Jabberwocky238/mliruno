#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.gt_si`: Check if a signed integer value is greater than another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.gt_si %b %c : i32
/// ```
#[mlir::op("wasmssa.gt_si", format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct GtSIOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
