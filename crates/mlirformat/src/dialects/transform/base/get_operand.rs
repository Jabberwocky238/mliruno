use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.get_operand",
    traits(TransformOpInterface, NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformValueHandleTypeInterface(result), MatchDims(raw_position_list, is_inverted, is_all), DenseI64ArrayAttr(raw_position_list))
)]
pub struct GetOperandOp {
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'static>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub result: Ty,
}

impl<'a> IRParse<'a> for GetOperandOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.get_operand", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.match_dims(p, "raw_position_list")?;
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for GetOperandOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let dims = syntax::show_dims(&self.raw_position_list, self.is_inverted, self.is_all);
        let d = syntax::dict(p, ssa.interners(), &s, &["raw_position_list", "is_inverted", "is_all"], &[], false);
        format!(" {}{dims}{d}{}", p.value(self.target), syntax::show_fn(ssa, &s))
    }
}
