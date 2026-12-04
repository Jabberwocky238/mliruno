#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.sigmoid`: Computes elementwise sigmoid of input.
///
/// Applies the sigmoid logistic function to each element of the input tensor:
/// $ sigmoid(x) = \frac{1}{1 + e^{-x}} $.
///
/// For quantized integer data types, the TABLE operator should be used instead.
/// Each implementation may choose an appropriate TABLE given the scale and zero
/// point of the input data. Eight or sixteen bit precision tables may be used
/// based on the input tensor to the sigmoid function.
#[mlir::op("tosa.sigmoid", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct SigmoidOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
