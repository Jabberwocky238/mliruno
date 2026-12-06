use super::*;

#[mlir::op(
    "transform.structured.lower_unpack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(empty_op, transpose_op, collapse_shape_op, extract_slice_op, copy_op),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct LowerUnPackOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "lowerUnpadLikeWithExtractSlice", default = "true")]
    pub lower_unpad_like_with_extract_slice: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub empty_op: Type<'static>,
    pub transpose_op: Type<'static>,
    pub collapse_shape_op: Type<'static>,
    pub extract_slice_op: Type<'static>,
    pub copy_op: Type<'static>,
}
