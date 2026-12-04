#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.concatenate`: Concatenates a list of tensors into a single tensor.
///
/// Concatenates a list input tensors and the output tensor with the same
/// dimension-rank.  The concatenation happens on the specified `dimension`
/// (0 <= dimension < dimRank).  The resulting `dimension` size is the
/// sum of all the input sizes for that dimension, while all the other
/// dimensions should have the same size in the input and output tensors.
///
/// Only statically-sized input tensors are accepted, while the output tensor
/// can be dynamically-sized.
///
/// Example:
///
/// ```mlir
/// %0 = sparse_tensor.concatenate %1, %2 { dimension = 0 : index }
///   : tensor<64x64xf64, #CSR>, tensor<64x64xf64, #CSR> to tensor<128x64xf64, #CSR>
/// ```
#[mlir::op("sparse_tensor.concatenate", format = "$inputs attr-dict `:` type($inputs) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, StageWithSortSparseOp), effects(), kinds(results = [K::Tensor]))]
pub struct ConcatenateOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[attr(int = "index")]
    pub dimension: Attribute<'a>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
