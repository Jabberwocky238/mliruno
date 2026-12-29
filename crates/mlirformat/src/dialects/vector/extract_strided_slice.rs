use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.extract_strided_slice",
    format = "$source attr-dict `:` type($source) `to` qualified(type($result))",
    traits(Pure, ExtractStridedSlice(source, offsets, sizes, strides, result))
)]
pub struct ExtractStridedSliceOp {
    pub source: ValueId,
    pub offsets: Attr,
    pub sizes: Attr,
    pub strides: Attr,
    pub result: Ty,
}
