#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.extract`: element extraction operation
///
/// The `tensor.extract` op reads a ranked tensor and returns one element as
/// specified by the given indices. The result of the op is a value with the
/// same type as the elements of the tensor. The arity of indices must match
/// the rank of the accessed value. All indices should all be of `index` type.
///
/// Example:
///
/// ```mlir
/// %4 = tensor.extract %t[%1, %2] : tensor<4x4xi32>
/// %5 = tensor.extract %rt[%1, %2] : tensor<?x?xi32>
/// ```
#[mlir::op("tensor.extract", asm_name = "extracted", format = "$tensor `[` $indices `]` attr-dict `:` type($tensor)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ExtractOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = tensor_ty)]
    pub result: Type<'a>,
}
