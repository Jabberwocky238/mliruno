use super::*;

#[mlir::op(
    "transform.structured.tile_reduction_using_for",
    format = "$target (`reduction_dims` `=` $reduction_dims^)? `by` `tile_sizes` `=` $tile_sizes attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(fill_op), TransformHandleTypeInterface(split_op), TransformHandleTypeInterface(combining_op), TransformHandleTypeInterface(for_op), I64ArrayAttr(reduction_dims), I64ArrayAttr(tile_sizes))
)]
pub struct TileReductionUsingForOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub reduction_dims: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub tile_sizes: Option<Attribute<'static>>,
    pub fill_op: Vec<Type<'static>>,
    pub split_op: Type<'static>,
    pub combining_op: Type<'static>,
    pub for_op: Type<'static>,
}
