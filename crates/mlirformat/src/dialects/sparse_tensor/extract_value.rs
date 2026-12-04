#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.extract_value`: Extracts a value from a sparse tensor using an iterator.
///
/// The `sparse_tensor.extract_value` operation extracts the value
/// pointed to by a sparse iterator from a sparse tensor.
///
/// Example:
///
/// ```mlir
/// %val = sparse_tensor.extract_value %sp at %it
///      : tensor<?x?xf32, #CSR>, !sparse_tensor.iterator<#CSR, lvl = 1>
/// ```
#[mlir::op("sparse_tensor.extract_value", format = "$tensor `at` $iterator attr-dict `:` type($tensor)`,` qualified(type($iterator))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor, K::Any]))]
pub struct ExtractValOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(iterator_ty)]
    pub iterator: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(strip = "sparse_tensor.iterator")]
    pub iterator_ty: Type<'a>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'a>,
}
