#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.rank`: rank operation
///
/// The `tensor.rank` operation takes a tensor operand and returns its rank.
///
/// Example:
///
/// ```mlir
/// %0 = tensor.rank %arg0 : tensor<*xf32>
/// %1 = tensor.rank %arg1 : tensor<?x?xf32>
/// ```
#[mlir::op("tensor.rank", asm_name = "rank", format = "$tensor attr-dict `:` type($tensor)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Tensor], results = [K::Index]))]
pub struct RankOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
