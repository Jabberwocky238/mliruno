#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.get_stride`: Extract stride from OpenACC data bounds.
///
/// This operation extracts the stride value from an `acc.bounds` value.
/// If the data bounds does not have a stride specified, it defaults to 1.
///
/// Example:
/// ```mlir
/// %stride = acc.get_stride %bounds : (!acc.data_bounds_ty) -> index
/// ```
#[mlir::op("acc.get_stride", format = "$bounds attr-dict `:` `(` type($bounds) `)` `->` type($result)", results(result), effects(), kinds(results = [K::Index]))]
pub struct GetStrideOp<'a> {
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
