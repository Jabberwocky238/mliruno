use super::*;

#[mlir::op(
    "sparse_tensor.slice.stride",
    format = "$slice `at` $dim attr-dict `:` type($slice)",
    traits(AnyTypeOf<AnySparseTensorSlice>(slice), Index(stride), SliceDim(slice, dim))
)]
pub struct ToSliceStrideOp {
    pub slice: ValueId,
    #[attr(int = "index")]
    pub dim: Attribute<'static>,
    #[dtype(is = index)]
    pub stride: Type<'static>,
}
