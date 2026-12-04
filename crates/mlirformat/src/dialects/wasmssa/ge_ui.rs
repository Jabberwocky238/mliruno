#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.ge_ui`: Check if an unsigned integer value is greater or equal to another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.ge_ui %b %c : i32
/// ```
#[mlir::op("wasmssa.ge_ui", format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict", results(result), kinds(results = [K::Integer]))]
pub struct GeUIOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}
