#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.number_of_entries`: Returns the number of entries that are stored in the tensor.
///
/// Returns the number of entries that are stored in the given sparse tensor.
/// Note that this is typically the number of nonzero elements in the tensor,
/// but since explicit zeros may appear in the storage formats, the more
/// accurate nomenclature is used.
///
/// Example:
///
/// ```mlir
/// %noe = sparse_tensor.number_of_entries %tensor : tensor<64x64xf64, #CSR>
/// ```
#[mlir::op("sparse_tensor.number_of_entries", format = "$tensor attr-dict `:` type($tensor)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::Index]))]
pub struct NumberOfEntriesOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
