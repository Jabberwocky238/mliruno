#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.sub`: Elementwise subtraction operator.
///
/// Elementwise subtraction of input1 and input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match.
///
/// This operation is not pure. Undefined behaviour may occur if the calculated
/// result underflows.
#[mlir::op("tosa.sub", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct SubOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
