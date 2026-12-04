#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.get_extent`: Extract extent from OpenACC data bounds.
///
/// This operation extracts the extent value from an `acc.bounds` value.
/// If the data bounds does not have an extent specified, it is computed
/// from the upperbound.
///
/// Example:
/// ```mlir
/// %extent = acc.get_extent %bounds : (!acc.data_bounds_ty) -> index
/// ```
#[mlir::op("acc.get_extent", format = "$bounds attr-dict `:` `(` type($bounds) `)` `->` type($result)", results(result), effects(), kinds(results = [K::Index]))]
pub struct GetExtentOp<'a> {
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
