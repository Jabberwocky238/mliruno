use super::*;

#[mlir::op(
    "transform.structured.split_reduction",
    format = "$target attr-dict `:`functional-type(operands, results)",
    results(init_or_alloc_op, fill_op, split_linalg_op, combining_linalg_op),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct SplitReductionOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64", default = "0")]
    pub split_factor: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "0")]
    pub insert_split_dimension: Option<Attribute<'static>>,
    #[attr]
    pub inner_parallel: bool,
    #[attr]
    pub use_scaling_algorithm: bool,
    #[attr]
    pub use_alloc: bool,
    pub target_ty: Type<'static>,
    pub init_or_alloc_op: Type<'static>,
    pub fill_op: Type<'static>,
    pub split_linalg_op: Type<'static>,
    pub combining_linalg_op: Type<'static>,
}
