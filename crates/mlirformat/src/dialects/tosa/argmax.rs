#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.argmax`: Perform argmax on the input.
///
/// This returns the index with the largest value across the given axis of the
/// input tensor. If multiple locations have equal values, returns the first
/// match along the search axis.
///
/// This operation is not pure. Undefined behaviour may occur if the max index
/// is out of bounds for the output data type.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.argmax", results(output), traits(TosaOp, TosaResolvableShapeOperands), effects(), ods("axis" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "nan_mode" = C::DialectCases("tosa.nan_mode", Pick::OneOf(&["PROPAGATE", "IGNORE"]))), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct ArgMaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
