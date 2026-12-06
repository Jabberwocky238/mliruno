use super::*;

#[mlir::op(
    "transform.structured.lower_unpack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct LowerUnPackOp {
    pub target: ValueId,
    #[name = "lowerUnpadLikeWithExtractSlice"]
    #[attr(default = "true")]
    pub lower_unpad_like_with_extract_slice: Option<Attribute<'static>>,
    pub empty_op: Type<'static>,
    pub transpose_op: Type<'static>,
    pub collapse_shape_op: Type<'static>,
    pub extract_slice_op: Type<'static>,
    pub copy_op: Type<'static>,
}
