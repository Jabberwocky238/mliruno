use super::*;

use super::super::syntax;

/// MLIR 的格式：`$operand_handle `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))`
#[mlir::op(
    "transform.match.structured.input",
    results(result),
    traits(SingleOpMatcherOpTrait)
)]
pub struct MatchStructuredInputOp {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'static>,
    #[attr]
    pub is_inverted: bool,
    #[attr]
    pub is_all: bool,
    #[attr]
    pub permutation: bool,
    #[attr]
    pub projected_permutation: bool,
    pub operand_handle_ty: Type<'static>,
    pub result: Option<Type<'static>>,
}

impl<'a> IRParse<'a> for MatchStructuredInputOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.match.structured.input", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.match_dims(p, "raw_position_list")?;
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, true)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(p)
    }
}

impl IRPrint for MatchStructuredInputOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let dims = syntax::show_dims(&self.raw_position_list, self.is_inverted, self.is_all);
        let d = syntax::dict(p, &s, &["raw_position_list", "is_inverted", "is_all"], &[], false);
        format!(" {}{dims}{d} : {}", p.value(self.operand_handle), syntax::show_semi(ssa.value_type(self.operand_handle), self.result.as_slice()))
    }
}
