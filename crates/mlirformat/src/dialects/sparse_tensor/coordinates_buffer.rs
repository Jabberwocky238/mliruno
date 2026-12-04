#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.coordinates_buffer`: Extracts the linear coordinates array from a tensor
///
/// Returns the linear coordinates array for a sparse tensor with
/// a trailing COO region with at least two levels.  It is an error
/// if the tensor doesn't contain such a COO region.  This is similar
/// to the `bufferization.to_buffer` operation in the sense that it
/// provides a bridge between a tensor world view and a bufferized
/// world view.  Unlike the `bufferization.to_buffer` operation,
/// however, this operation actually lowers into code that extracts
/// the linear coordinates array from the sparse storage scheme that
/// stores the coordinates for the COO region as an array of structures.
/// For example, a 2D COO sparse tensor with two non-zero elements at
/// coordinates (1, 3) and (4, 6) are stored in a linear buffer as
/// (1, 4, 3, 6) instead of two buffer as (1, 4) and (3, 6).
///
/// Writing into the result of this operation is undefined behavior.
///
/// Example:
///
/// ```mlir
/// %1 = sparse_tensor.coordinates_buffer %0
///    : tensor<64x64xf64, #COO> to memref<?xindex>
/// ```
#[mlir::op("sparse_tensor.coordinates_buffer", format = "$tensor attr-dict `:` type($tensor) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::MemRef]))]
pub struct ToCoordinatesBufferOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    pub result: Type<'a>,
}
