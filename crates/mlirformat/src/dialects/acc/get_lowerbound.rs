#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.get_lowerbound`: Extract lowerbound from OpenACC data bounds.
///
/// This operation extracts the lowerbound value from an `acc.bounds` value.
/// If the data bounds does not have a lowerbound specified, it means it is zero.
///
/// Example:
/// ```mlir
/// %lb = acc.get_lowerbound %bounds : (!acc.data_bounds_ty) -> index
/// ```
#[mlir::op("acc.get_lowerbound", format = "$bounds attr-dict `:` `(` type($bounds) `)` `->` type($result)", results(result), effects(), kinds(results = [K::Index]))]
pub struct GetLowerboundOp<'a> {
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
