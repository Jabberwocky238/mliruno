use super::*;

#[mlir::op(
    "transform.match.structured.classify_convolution_dims",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    results(batch, output_image, output_channel, filter_loop, input_channel, depth, strides, dilations),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredClassifyConvolutionDimsOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'static>,
    pub batch: Type<'static>,
    pub output_image: Type<'static>,
    pub output_channel: Type<'static>,
    pub filter_loop: Type<'static>,
    pub input_channel: Type<'static>,
    pub depth: Type<'static>,
    pub strides: Type<'static>,
    pub dilations: Type<'static>,
}
