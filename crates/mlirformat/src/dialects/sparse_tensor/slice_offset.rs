use super::*;

#[mlir::op(
    "sparse_tensor.slice.offset",
    format = "$slice `at` $dim attr-dict `:` type($slice)",
    traits(AnyTypeOf<AnySparseTensorSlice>(slice), Index(offset), SliceDim(slice, dim))
)]
pub struct ToSliceOffsetOp {
    pub slice: ValueId,
    #[attr(int = "index")]
    pub dim: Attribute<'static>,
    #[dtype(is = index)]
    pub offset: Type<'static>,
}
