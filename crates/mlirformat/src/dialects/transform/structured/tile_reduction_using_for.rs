use super::*;

#[mlir::op(
    "transform.structured.tile_reduction_using_for",
    format = "$target (`reduction_dims` `=` $reduction_dims^)? `by` `tile_sizes` `=` $tile_sizes attr-dict `:` functional-type(operands, results)",
    results(fill_op, split_op, combining_op, for_op),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct TileReductionUsingForOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "[]")]
    pub reduction_dims: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub tile_sizes: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub fill_op: Vec<Type<'static>>,
    pub split_op: Type<'static>,
    pub combining_op: Type<'static>,
    pub for_op: Type<'static>,
}
