#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.select`: Elementwise select operator.
///
/// Elementwise select of the output based on a condition.
#[mlir::op("tosa.select", format = "$input1 `,` $input2 `,` $input3 attr-dict `:` functional-type($input1 $input2 $input3, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor, K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct SelectOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[slot(input3_ty)]
    pub input3: ValueId,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub input3_ty: Type<'a>,
    pub output: Type<'a>,
}
