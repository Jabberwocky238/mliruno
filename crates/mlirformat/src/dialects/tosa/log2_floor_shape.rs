#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.log2_floor_shape`: Elementwise floor base-2 logarithm of shapes.
///
/// Computation of the base two logarithm of each element in input. Result is rounded down.
#[mlir::op("tosa.log2_floor_shape", format = "$input attr-dict `:` functional-type($input, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks), effects())]
pub struct Log2FloorShapeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
