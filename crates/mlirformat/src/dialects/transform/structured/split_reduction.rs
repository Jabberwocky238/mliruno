use super::*;

#[mlir::op(
    "transform.structured.split_reduction",
    format = "$target attr-dict `:`functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(init_or_alloc_op), TransformHandleTypeInterface(fill_op), TransformHandleTypeInterface(split_linalg_op), TransformHandleTypeInterface(combining_linalg_op), I64Attr(split_factor), I64Attr(insert_split_dimension))
)]
pub struct SplitReductionOp {
    pub target: ValueId,
    #[attr(int = "i64", default = "0")]
    pub split_factor: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "0")]
    pub insert_split_dimension: Option<Attribute<'static>>,
    pub inner_parallel: bool,
    pub use_scaling_algorithm: bool,
    pub use_alloc: bool,
    pub init_or_alloc_op: Type<'static>,
    pub fill_op: Type<'static>,
    pub split_linalg_op: Type<'static>,
    pub combining_linalg_op: Type<'static>,
}
