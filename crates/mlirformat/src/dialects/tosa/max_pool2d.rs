#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.max_pool2d`: Performs max pooling on the input.
///
/// This performs a max pooling over the given input tensor. A sliding window of
/// size given by <kernel size> is passed over the input tensor, with the
/// maximum value being placed in the
/// output tensor.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.max_pool2d", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("nan_mode" = C::DialectCases("tosa.nan_mode", Pick::OneOf(&["PROPAGATE", "IGNORE"]))), kinds(operands = [K::Tensor], results = [K::Tensor]))]
pub struct MaxPool2dOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(dense = "i64")]
    pub kernel: Attribute<'a>,
    #[attr(dense = "i64")]
    pub stride: Attribute<'a>,
    #[attr(dense = "i64")]
    pub pad: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
