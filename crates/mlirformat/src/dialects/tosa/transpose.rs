#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.transpose`: Transpose operator.
///
/// Permutes the dimensions of the input tensor input1 based on the perms
/// argument. Each value in the perms list must be a valid dimension of the
/// input tensor and may not be repeated.
#[mlir::op("tosa.transpose", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("perms" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct TransposeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(dense = "i32")]
    pub perms: Attribute<'a>,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
