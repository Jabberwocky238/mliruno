#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.greater_equal`: Returns the truth value of (input1 >= input2) element-wise.
///
/// Elementwise comparison operation.
#[mlir::op("tosa.greater_equal", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultRank, SameOperandsElementType, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct GreaterEqualOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
