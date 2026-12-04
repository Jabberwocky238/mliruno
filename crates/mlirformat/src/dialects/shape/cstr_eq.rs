#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_eq`: Determines if all input shapes are equal
///
/// Given 1 or more input shapes, determine if all shapes are the exact same.
///
/// "cstr" operations represent runtime assertions.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_eq [1,2], [1,2], [1,2] // Passing
/// %w1 = shape.cstr_eq [2,2], [1,2] // Failure
/// ```
#[mlir::op("shape.cstr_eq", format = "$shapes attr-dict `:` type($shapes)", results(result), traits(IsCommutative))]
pub struct CstrEqOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}
