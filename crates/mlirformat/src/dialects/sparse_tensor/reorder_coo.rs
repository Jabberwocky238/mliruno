#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.reorder_coo`: Reorder the input COO such that it has the the same order as the output COO
///
/// Reorders the input COO to the same order as specified by the output format.
/// E.g., reorder an unordered COO into an ordered one.
///
/// The input and result COO tensor must have the same element type, position type and
/// coordinate type. At the moment, the operation also only supports ordering
/// input and result COO with the same dim2lvl map.
///
/// Example:
///
/// ```mlir
/// %res = sparse_tensor.reorder_coo quick_sort %coo : tensor<?x?xf64 : #Unordered_COO> to
///                                                    tensor<?x?xf64 : #Ordered_COO>
///
/// ```
#[mlir::op("sparse_tensor.reorder_coo", format = "$algorithm $input_coo attr-dict`:` type($input_coo) `to` type($result_coo)", results(result_coo), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("algorithm" = C::DialectCases("sparse_tensor.SparseTensorSortAlgorithm", Pick::OneOf(&["hybrid_quick_sort", "insertion_sort_stable", "quick_sort", "heap_sort"]))), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct ReorderCOOOp<'a> {
    #[slot(input_coo_ty)]
    pub input_coo: ValueId,
    #[attr(dialect = "sparse_tensor<SparseTensorSortAlgorithm")]
    pub algorithm: Attribute<'a>,
    pub input_coo_ty: Type<'a>,
    pub result_coo: Type<'a>,
}
