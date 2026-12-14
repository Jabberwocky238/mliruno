use super::*;

#[mlir::op(
    "transform.structured.lower_unpack",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, AnyTypeOf<Transform_LinalgUnpackOp>(target), AnyTypeOf<Transform_TensorEmptyOp>(empty_op), AnyTypeOf<Transform_LinalgTransposeOp>(transpose_op), AnyTypeOf<Transform_TensorCollapseShapeOp>(collapse_shape_op), AnyTypeOf<Transform_TensorExtractSliceOp>(extract_slice_op), AnyTypeOf<Transform_LinalgCopyOp>(copy_op), BoolAttr(lower_unpad_like_with_extract_slice))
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
