#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.logical_and`: Returns the truth value of input1 AND input2 element-wise.
///
/// Elementwise logical AND of input1 and input2. Axis of size 1 will be
/// broadcast, as necessary. Rank of input tensors must match.
#[mlir::op("tosa.logical_and", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct LogicalAndOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
