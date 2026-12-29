use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns",
    format = "`to` $target $patterns attr-dict `:` type($target)",
    traits(TransformOpInterface, HasOnlyGraphRegion, NoTerminator, SingleBlock, I64Attr(max_iterations), I64Attr(max_num_rewrites))
)]
pub struct ApplyPatternsOp {
    pub target: ValueId,
    pub apply_cse: bool,
    #[attr(int = "i64", default = "-1")]
    pub max_iterations: Option<Attr>,
    #[attr(int = "i64", default = "-1")]
    pub max_num_rewrites: Option<Attr>,
    pub patterns: RegionId,
}
