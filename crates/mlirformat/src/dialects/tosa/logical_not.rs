#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.logical_not`: Returns the truth value of NOT input1 element-wise.
///
/// Elementwise logical NOT of input.
#[mlir::op("tosa.logical_not", format = "$input1 attr-dict `:` functional-type($input1, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct LogicalNotOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'a>,
    pub output: Type<'a>,
}
