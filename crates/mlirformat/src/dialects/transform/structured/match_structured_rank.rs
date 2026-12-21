use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$operand_handle attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($rank), "false")`
#[mlir::op(
    "transform.match.structured.rank",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(rank))
)]
pub struct MatchStructuredRankOp {
    pub operand_handle: ValueId,
    pub rank: Ty,
}

impl<'a> IRParse<'a> for MatchStructuredRankOp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.match.structured.rank", false)
    }
}

impl IRPrint for MatchStructuredRankOp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, &self.state(ssa.interners()), &[])
    }
}
