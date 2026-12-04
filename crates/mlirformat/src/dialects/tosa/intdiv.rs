#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.intdiv`: Integer divide operator.
///
/// Elementwise integer divide of input1 by input2. Axis of size 1 will be
/// broadcast as necessary. Rank of input tensors must match. The result of the
/// divide is truncated towards zero. Expected use is for operations on
/// non-scaled integers. Floating point divide should use RECIPROCAL and MUL.
/// Quantized integer divide should use TABLE (for 1/x) and MUL.
///
/// This operation is not pure. Undefined behaviour may occur on division by zero.
#[mlir::op("tosa.intdiv", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct IntDivOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
