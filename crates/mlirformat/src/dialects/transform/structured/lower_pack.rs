use super::*;

#[mlir::op(
    "transform.structured.lower_pack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, AnyTypeOf<Transform_LinalgPackOp>(target), AnyTypeOf<Transform_TensorPadOp>(pad_op), AnyTypeOf<Transform_TensorExpandShapeOp>(expand_shape_op), AnyTypeOf<Transform_LinalgTransposeOp>(transpose_op), BoolAttr(lower_pad_like_with_insert_slice))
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
