use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$operand_handle `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))`
#[mlir::op(
    "transform.match.structured.input",
    traits(TransformOpInterface, TransformHandleTypeInterface(operand_handle), MatchStructuredOperand(raw_position_list, is_inverted, is_all, permutation, projected_permutation, result), DenseI64ArrayAttr(raw_position_list))
)]
pub struct MatchStructuredInputOp {
    pub operand_handle: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attr,
    pub is_inverted: bool,
    pub is_all: bool,
    pub permutation: bool,
    pub projected_permutation: bool,
    pub result: Option<Ty>,
}

impl<'a> IRParse<'a> for MatchStructuredInputOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.match.structured.input", false);
        let v = p.value(ssa)?;
        f.operand(v);
        f.match_dims(p, "raw_position_list")?;
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, true)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(ssa, p)
    }
}

impl IRPrint for MatchStructuredInputOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let dims = syntax::show_dims(itn, self.raw_position_list, self.is_inverted, self.is_all);
        let d = syntax::dict::<Self>(p, itn, &s, &["raw_position_list", "is_inverted", "is_all"], &[], false);
        format!(" {}{dims}{d} : {}", p.value(self.operand_handle), syntax::show_semi(itn, ssa.value(self.operand_handle).ty(), self.result.as_slice()))
    }
}
