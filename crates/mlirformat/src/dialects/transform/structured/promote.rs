use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.promote",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), I64ArrayAttr(operands_to_promote), I64Attr(alignment))
)]
pub struct PromoteOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub operands_to_promote: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub use_full_tile_buffers: Option<Attribute<'static>>,
    pub use_full_tiles_by_default: bool,
    pub use_original_subview_size: bool,
    pub use_alloca: bool,
    pub memory_space: Option<Attribute<'static>>,
    pub mapping: Option<Attribute<'static>>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'static>>,
    pub transformed: Ty,
}

impl<'a> IRParse<'a> for PromoteOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.structured.promote", false)
    }
}

impl IRPrint for PromoteOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, &self.state(ssa.interners()), &[("operands_to_promote", "[]"), ("use_full_tile_buffers", "[]")])
    }
}
