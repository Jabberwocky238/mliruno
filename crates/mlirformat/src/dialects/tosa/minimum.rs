#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.minimum`: Elementwise Minimum.
///
/// Elementwise minimum of input1 and input2. Axis of size 1
/// will be broadcast, as necessary. Rank of input tensors must match.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.minimum", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), ods("nan_mode" = C::DialectCases("tosa.nan_mode", Pick::OneOf(&["PROPAGATE", "IGNORE"]))), kinds(operands = [K::Tensor, K::Tensor], results = [K::Tensor]))]
pub struct MinimumOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(input2_ty)]
    pub input2: ValueId,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input1_ty: Type<'a>,
    pub input2_ty: Type<'a>,
    pub output: Type<'a>,
}
