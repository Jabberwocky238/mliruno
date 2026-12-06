use super::*;

#[mlir::op(
    "transform.structured.lower_pack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct LowerPackOp {
    pub target: ValueId,
    #[name = "lowerPadLikeWithInsertSlice"]
    #[attr(default = "true")]
    pub lower_pad_like_with_insert_slice: Option<Attribute<'static>>,
    pub pad_op: Type<'static>,
    pub expand_shape_op: Type<'static>,
    pub transpose_op: Type<'static>,
}
