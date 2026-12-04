#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.max_pool2d_adaptive`: Performs max pooling on the input.
///
/// This performs a max pooling over the given input tensor. A sliding window of
/// size given by <kernel size> is passed over the input tensor, with the
/// maximum value being placed in the output tensor.
/// Compared to MAX_POOL2D, MAX_POOL2D_ADAPTIVE has the kernel, stride,
/// pad arguments as inputs rather than attributes.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("tosa.max_pool2d_adaptive", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands), effects(), ods("nan_mode" = C::DialectCases("tosa.nan_mode", Pick::OneOf(&["PROPAGATE", "IGNORE"]))), kinds(operands = [K::Tensor, K::Any, K::Any, K::Any], results = [K::Tensor]))]
pub struct MaxPool2dAdaptiveOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(kernel_ty)]
    pub kernel: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub kernel_ty: Type<'a>,
    pub stride_ty: Type<'a>,
    pub pad_ty: Type<'a>,
    pub output: Type<'a>,
}
