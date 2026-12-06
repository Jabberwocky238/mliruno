use super::*;

#[mlir::op(
    "transform.apply_patterns",
    format = "`to` $target $patterns attr-dict `:` type($target)",
    traits(HasOnlyGraphRegion, NoTerminator, ReportTrackingListenerFailuresOpTrait, SingleBlock, TransformEachOpTrait)
)]
pub struct ApplyPatternsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub apply_cse: bool,
    #[attr(int = "i64", default = "-1")]
    pub max_iterations: Option<Attribute<'static>>,
    #[attr(int = "i64", default = "-1")]
    pub max_num_rewrites: Option<Attribute<'static>>,
    #[region]
    pub patterns: RegionId,
    pub target_ty: Type<'static>,
}
