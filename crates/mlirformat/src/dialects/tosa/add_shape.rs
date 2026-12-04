#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.add_shape`: Elementwise addition of shapes.
///
/// Elementwise addition of input1 and input2. Size of shapes must match.
#[mlir::op("tosa.add_shape", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks), effects())]
pub struct AddShapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input2_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}
