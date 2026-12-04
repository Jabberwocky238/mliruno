#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.gt_ui`: Check if an unsigned integer value is greater than another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.gt_ui %b %c : i32
/// ```
#[mlir::op("wasmssa.gt_ui", format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct GtUIOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
