#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.reduce_max`: Reduce Max operator.
///
/// Reduce a tensor along the given axis with a maximum operation.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.reduce_max", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects())]
pub struct ReduceMaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
