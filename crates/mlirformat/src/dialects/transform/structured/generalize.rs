use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.generalize",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct GeneralizeOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}

impl<'a> IRParse<'a> for GeneralizeOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.structured.generalize", false)
    }
}

impl IRPrint for GeneralizeOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, &self.state(), &[])
    }
}
