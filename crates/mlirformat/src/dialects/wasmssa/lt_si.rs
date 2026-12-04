#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.lt_si`: Check if a signed integer value is less than another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.lt_si %b %c : i32
/// ```
#[mlir::op("wasmssa.lt_si", format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct LtSIOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
