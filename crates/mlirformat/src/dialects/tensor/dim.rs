#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.dim`: dimension index operation
///
/// The `tensor.dim` operation takes a tensor and a dimension operand of type
/// `index`. It returns the size of the requested dimension of the given
/// tensor. If the dimension index is out of bounds, the behavior is undefined.
///
/// The specified tensor type is that of the first operand.
///
/// Example:
///
/// ```mlir
/// // Always returns 4, can be constant folded:
/// %c0 = arith.constant 0 : index
/// %x = tensor.dim %A, %c0 : tensor<4x?xf32>
///
/// // Return the dynamic dimension of %A.
/// %c1 = arith.constant 1 : index
/// %y = tensor.dim %A, %c1 : tensor<4x?xf32>
///
/// // Equivalent generic form:
/// %x = "tensor.dim"(%A, %c0) : (tensor<4x?xf32>, index) -> index
/// %y = "tensor.dim"(%A, %c1) : (tensor<4x?xf32>, index) -> index
/// ```
#[mlir::op("tensor.dim", asm_name = "dim", format = "attr-dict $source `,` $index `:` type($source)", results(result), traits(ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor, K::Index], results = [K::Index]))]
pub struct DimOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
