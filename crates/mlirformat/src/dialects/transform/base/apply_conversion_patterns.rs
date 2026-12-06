use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns",
    format = "`to` $target $patterns (`with` `type_converter` $default_type_converter_region^)? attr-dict `:` type($target)",
    traits(HasOnlyGraphRegion, NoTerminator, ReportTrackingListenerFailuresOpTrait, SingleBlock)
)]
pub struct ApplyConversionPatternsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub legal_ops: Option<Attribute<'static>>,
    pub illegal_ops: Option<Attribute<'static>>,
    pub legal_dialects: Option<Attribute<'static>>,
    pub illegal_dialects: Option<Attribute<'static>>,
    #[attr]
    pub partial_conversion: bool,
    #[attr]
    pub preserve_handles: bool,
    #[region]
    pub patterns: RegionId,
    #[region]
    pub default_type_converter_region: Vec<RegionId>,
    pub target_ty: Type<'static>,
}
