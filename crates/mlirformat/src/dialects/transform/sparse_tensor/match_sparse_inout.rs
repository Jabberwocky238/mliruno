use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($result), "false")`
#[mlir::op(
    "transform.sparse_tensor.match.sparse_inout",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result))
)]
pub struct MatchSparseInOut {
    pub target: ValueId,
    pub result: Ty,
}

impl<'a> IRParse<'a> for MatchSparseInOut {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.sparse_tensor.match.sparse_inout", false)
    }
}

impl IRPrint for MatchSparseInOut {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, &self.state(ssa.interners()), &[])
    }
}
