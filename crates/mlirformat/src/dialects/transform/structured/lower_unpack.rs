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
    pub empty_op: Ty,
    pub transpose_op: Ty,
    pub collapse_shape_op: Ty,
    pub extract_slice_op: Ty,
    pub copy_op: Ty,
}
