use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.specialize",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), BoolAttr(emit_category))
)]
pub struct SpecializeOp {
    pub target: ValueId,
    #[attr(default = "false")]
    pub emit_category: Option<Attribute<'static>>,
    pub transformed: Ty,
}

impl<'a> IRParse<'a> for SpecializeOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.structured.specialize", false)
    }
}

impl IRPrint for SpecializeOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, &self.state(ssa.interners()), &[("emit_category", "false")])
    }
}
