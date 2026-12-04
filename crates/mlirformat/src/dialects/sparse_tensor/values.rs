#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.values`: Extracts numerical values array from a tensor
///
/// Returns the values array of the sparse storage format for the given
/// sparse tensor, independent of the actual dimension. This is similar to
/// the `bufferization.to_buffer` operation in the sense that it provides a bridge
/// between a tensor world view and a bufferized world view. Unlike the
/// `bufferization.to_buffer` operation, however, this sparse operation actually
/// lowers into code that extracts the values array from the sparse storage
/// scheme (either by calling a support library or through direct code).
///
/// Writing into the result of this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %1 = sparse_tensor.values %0 : tensor<64x64xf64, #CSR> to memref<?xf64>
/// ```
#[mlir::op("sparse_tensor.values", format = "$tensor attr-dict `:` type($tensor) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::MemRef]))]
pub struct ToValuesOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    pub result: Type<'a>,
}
