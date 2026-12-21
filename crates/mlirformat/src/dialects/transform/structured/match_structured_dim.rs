use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$operand_handle `[`custom<TransformMatchDims>($raw_dim_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))`
#[mlir::op(
    "transform.match.structured.dim",
    traits(TransformOpInterface, SingleOpMatcherOpTrait, TransformHandleTypeInterface(operand_handle), TransformParamTypeInterface(result), MatchStructuredDim(raw_dim_list, is_inverted, is_all, parallel, reduction), DenseI64ArrayAttr(raw_dim_list))
)]
pub struct MatchStructuredDimOp {
    pub operand_handle: ValueId,
    #[attr(dense = "i64")]
    pub raw_dim_list: Attribute<'static>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub parallel: bool,
    pub reduction: bool,
    pub result: Option<Ty>,
}

impl<'a> IRParse<'a> for MatchStructuredDimOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.match.structured.dim", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.match_dims(p, "raw_dim_list")?;
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, true)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(ssa, p)
    }
}

impl IRPrint for MatchStructuredDimOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let dims = syntax::show_dims(&self.raw_dim_list, self.is_inverted, self.is_all);
        let d = syntax::dict(p, ssa.interners(), &s, &["raw_dim_list", "is_inverted", "is_all"], &[], false);
        format!(" {}{dims}{d} : {}", p.value(self.operand_handle), syntax::show_semi(ssa.value(self.operand_handle).ty(), &self.result.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>()))
    }
}
