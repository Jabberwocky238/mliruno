#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.clamp`: Computes clamp(features, min, max).
///
/// Clamp to an arbitrary minimum and maximum value.
/// Maximum and minimum values are specified as values in the range of the
/// input type.
/// No zero point subtraction is done to the values, thus to clamp to the zero
/// point value, the zero point itself should be supplied as the minimum value.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.clamp", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaOp, TosaResolvableShapeOperands), effects(), ods("nan_mode" = C::DialectCases("tosa.nan_mode", Pick::OneOf(&["PROPAGATE", "IGNORE"]))), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct ClampOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub min_val: Attribute<'a>,
    pub max_val: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
