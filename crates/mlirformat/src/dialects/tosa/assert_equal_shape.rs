#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.assert_equal_shape`: Verify two shapes are equal.
///
/// Verify input1 and input2 are equal. If allow_broadcast is set, shapes which
/// are broadcast compatible are allowed.
#[mlir::op("tosa.assert_equal_shape", format = "$input1 `,` $input2 attr-dict `:` functional-type($input1 $input2, )", traits(TosaOp, TosaResolvableShapeOperands, TosaShapeOperator, TosaShapeOperatorWithSameRanks), ods("allow_broadcast" = C::Bool))]
pub struct AssertEqualShapeOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    pub allow_broadcast: Attribute<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub input2_ty: Type<'a>,
}
