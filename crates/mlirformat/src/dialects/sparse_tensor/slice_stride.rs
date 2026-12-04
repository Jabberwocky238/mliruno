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
#[mlir::op(
    "sparse_tensor.slice.stride",
    format = "$slice `at` $dim attr-dict `:` type($slice)",
    results(stride),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("dim" = C::Index),
    kinds(
        operands = [K::Tensor],
        results = [K::Index]
    ),
    types(
        "slice" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "stride" = Tp::Index
    )
)]
pub struct ToSliceStrideOp<'a> {
    #[slot(slice_ty)]
    pub slice: ValueId,
    #[attr(int = "index")]
    pub dim: Attribute<'a>,
    pub slice_ty: Type<'a>,
    #[dtype(is = index)]
    pub stride: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept slice_stride_accept_0 {
            input: r#"#CSR_SLICE = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed)
}>

func.func @sparse_slice_stride(%arg0: tensor<2x8xf64, #CSR_SLICE>) -> index {
  %0 = sparse_tensor.slice.stride %arg0 at 1 : tensor<2x8xf64, #CSR_SLICE>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_slice_stride(%arg0: tensor<2x8xf64, #sparse>) -> index {
    %0 = sparse_tensor.slice.stride %arg0 at 1 : tensor<2x8xf64, #sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(1, 4, 1)>, d1 : #sparse_tensor<slice(1, 4, 2)>) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x8xf64, #sparse>) -> index, sym_name = "sparse_slice_stride"}> ({
  ^bb0(%arg0: tensor<2x8xf64, #sparse>):
    %0 = "sparse_tensor.slice.stride"(%arg0) <{dim = 1 : index}> : (tensor<2x8xf64, #sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
