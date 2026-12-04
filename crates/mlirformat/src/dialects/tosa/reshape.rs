#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reshape`: Reshape operator.
///
/// Returns a tensor with the same type/values as the input, with a new shape
/// specified by the shape argument. Reshape may operate on tensors of any rank.
/// No data conversion happens during a reshape operation.
#[mlir::op("tosa.reshape", format = "$input1 `,` $shape attr-dict `:` functional-type($input1 $shape, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Any], results = [K::Tensor]))]
pub struct ReshapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub shape_ty: Type<'a>,
    pub output: Type<'a>,
}
