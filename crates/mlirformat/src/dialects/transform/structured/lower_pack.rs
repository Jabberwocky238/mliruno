use super::*;

#[mlir::op(
    "transform.structured.lower_pack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(pad_op, expand_shape_op, transpose_op),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct LowerPackOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(name = "lowerPadLikeWithInsertSlice", default = "true")]
    pub lower_pad_like_with_insert_slice: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub pad_op: Type<'static>,
    pub expand_shape_op: Type<'static>,
    pub transpose_op: Type<'static>,
}
