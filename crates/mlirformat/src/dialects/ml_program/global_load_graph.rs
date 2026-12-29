use super::*;

use mlircontext::Attr;

/// `ml_program.global_load_graph @g ordering(%t -> !ml_program.token) : type`：按令牌排序的读
#[mlir::op(
    "ml_program.global_load_graph",
    traits(ReadsAny, SymbolRefAttr(global), AnyTypeOf<MLProgram_TokenType>(consume_tokens), AnyType(result), AnyTypeOf<MLProgram_TokenType>(produce_token))
)]
pub struct GlobalLoadGraphOp {
    pub global: Attr,
    #[name = "consumeTokens"]
    pub consume_tokens: Vec<ValueId>,
    pub result: Ty,
    #[name = "produceToken"]
    pub produce_token: Ty,
}

impl<'a> IRParse<'a> for GlobalLoadGraphOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let global = p.attr()?;
        let (consume_tokens, produce) = parse_ordering(ssa, p)?;
        p.expect(":")?;
        let result = p.ty()?;
        let attrs = p.opt_dict()?;
        Ok(GlobalLoadGraphOp { global, consume_tokens, result, produce_token: produce.unwrap_or_else(|| token_type(ssa.cfg().interners())), attrs })
    }
}

impl IRPrint for GlobalLoadGraphOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let ordering = print_ordering(ssa.cfg().interners(), p, &self.consume_tokens, Some(self.produce_token));
        format!(" {}{ordering} : {}{}", Printer::attr_text(ssa.cfg().interners(), self.global), Printer::type_text(itn, self.result), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]))
    }
}
