#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.coordinates`: Extracts the `level`-th coordinates array of the `tensor`
///
/// Returns the coordinates array of the tensor's storage at the given
/// level.  This is similar to the `bufferization.to_buffer` operation
/// in the sense that it provides a bridge between a tensor world view
/// and a bufferized world view.  Unlike the `bufferization.to_buffer`
/// operation, however, this sparse operation actually lowers into code
/// that extracts the coordinates array from the sparse storage itself
/// (either by calling a support library or through direct code).
///
/// Writing into the result of this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %1 = sparse_tensor.coordinates %0 { level = 1 : index }
///    : tensor<64x64xf64, #CSR> to memref<?xindex>
/// ```
#[mlir::op("sparse_tensor.coordinates", format = "$tensor attr-dict `:` type($tensor) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::MemRef]))]
pub struct ToCoordinatesOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[attr(int = "index")]
    pub level: Attribute<'a>,
    pub tensor_ty: Type<'a>,
    pub result: Type<'a>,
}
