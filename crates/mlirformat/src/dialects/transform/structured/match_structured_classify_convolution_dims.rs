use super::*;

#[mlir::op(
    "transform.match.structured.classify_convolution_dims",
    format = "$operand_handle attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(batch), TransformParamTypeInterface(output_image), TransformParamTypeInterface(output_channel), TransformParamTypeInterface(filter_loop), TransformParamTypeInterface(input_channel), TransformParamTypeInterface(depth), TransformParamTypeInterface(strides), TransformParamTypeInterface(dilations))
)]
pub struct MatchStructuredClassifyConvolutionDimsOp {
    pub operand_handle: ValueId,
    pub batch: Ty,
    pub output_image: Ty,
    pub output_channel: Ty,
    pub filter_loop: Ty,
    pub input_channel: Ty,
    pub depth: Ty,
    pub strides: Ty,
    pub dilations: Ty,
}
