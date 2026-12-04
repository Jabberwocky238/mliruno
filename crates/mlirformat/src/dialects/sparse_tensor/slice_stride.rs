#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.slice.stride`: Extracts the stride of the sparse tensor slice at the given dimension
///
/// Extracts the stride of the sparse tensor slice at the given dimension.
///
/// Currently, sparse tensor slices are still a work in progress, and only
/// works when runtime library is disabled (i.e., running the sparsifier
/// with `enable-runtime-library=false`).
///
/// Example:
///
/// ```mlir
/// %0 = tensor.extract_slice %s[%v1, %v2][64, 64][%s1, %s2] : tensor<128x128xf64, #DCSR>
///                                                         to tensor<64x64xf64, #Slice>
///
/// %1 = sparse_tensor.slice.stride %0 at 0 : tensor<64x64xf64, #Slice>
/// %2 = sparse_tensor.slice.stride %0 at 1 : tensor<64x64xf64, #Slice>
/// // %1 = %s1
/// // %2 = %s2
///
/// ```
#[mlir::op("sparse_tensor.slice.stride", format = "$slice `at` $dim attr-dict `:` type($slice)", results(stride), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dim" = C::Index), kinds(operands = [K::Tensor], results = [K::Index]))]
pub struct ToSliceStrideOp<'a> {
    #[slot(slice_ty)]
    pub slice: ValueId,
    #[attr(int = "index")]
    pub dim: Attribute<'a>,
    pub slice_ty: Type<'a>,
    #[dtype(is = index)]
    pub stride: Type<'a>,
}
