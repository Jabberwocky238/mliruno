#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.exp2_shape`: Elementwise base-2 exponential of shapes.
///
/// Computation of raising two to the power of each element in input.
#[mlir::op("tosa.exp2_shape", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks), effects())]
pub struct Exp2ShapeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
