#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.rsqrt`: Elementwise 1/sqrt operator.
///
/// Elementwise reciprocal square root operation. For integer operation, a TABLE
/// should be used with the appropriate ranges.
#[mlir::op("tosa.rsqrt", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct RsqrtOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
