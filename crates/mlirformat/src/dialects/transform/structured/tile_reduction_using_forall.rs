use super::*;

#[mlir::op(
    "transform.structured.tile_reduction_using_forall",
    format = "$target (`reduction_dims` `=` $reduction_dims^)? `by` (`num_threads` `=` $num_threads^)? (`tile_sizes` `=` $tile_sizes^)? (`mapping` `=` $mapping^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(fill_op), TransformHandleTypeInterface(split_op), TransformHandleTypeInterface(combining_op), TransformHandleTypeInterface(forall_op), I64ArrayAttr(reduction_dims), DenseI64ArrayAttr(num_threads), DenseI64ArrayAttr(tile_sizes))
)]
pub struct TileReductionUsingForallOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub reduction_dims: Option<Attribute<'static>>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub num_threads: Option<Attribute<'static>>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub tile_sizes: Option<Attribute<'static>>,
    pub mapping: Option<Attribute<'static>>,
    pub fill_op: Vec<Type<'static>>,
    pub split_op: Type<'static>,
    pub combining_op: Type<'static>,
    pub forall_op: Type<'static>,
}
