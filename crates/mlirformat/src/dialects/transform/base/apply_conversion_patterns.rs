use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_conversion_patterns",
    format = "`to` $target $patterns (`with` `type_converter` $default_type_converter_region^)? attr-dict `:` type($target)",
    traits(TransformOpInterface, HasOnlyGraphRegion, NoTerminator, SingleBlock)
)]
pub struct ApplyConversionPatternsOp {
    pub target: ValueId,
    pub legal_ops: Option<Attr>,
    pub illegal_ops: Option<Attr>,
    pub legal_dialects: Option<Attr>,
    pub illegal_dialects: Option<Attr>,
    pub partial_conversion: bool,
    pub preserve_handles: bool,
    pub patterns: RegionId,
    pub default_type_converter_region: Vec<RegionId>,
}
