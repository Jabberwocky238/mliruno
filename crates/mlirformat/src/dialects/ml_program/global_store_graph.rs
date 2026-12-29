use super::*;

use mlircontext::Attr;

/// `ml_program.global_store_graph @g = %v ordering(%t -> !ml_program.token) : type`：按令牌排序的写
#[mlir::op(
    "ml_program.global_store_graph",
    traits(ReadsAny, SymbolRefAttr(global), AnyType(value), AnyTypeOf<MLProgram_TokenType>(consume_tokens), AnyTypeOf<MLProgram_TokenType>(produce_token))
)]
pub struct GlobalStoreGraphOp {
    pub global: Attr,
    pub value: ValueId,
    #[name = "consumeTokens"]
    pub consume_tokens: Vec<ValueId>,
    #[name = "produceToken"]
    pub produce_token: Ty,
}

impl<'a> IRParse<'a> for GlobalStoreGraphOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let global = p.attr()?;
        p.expect("=")?;
        let value = p.value(ssa)?;
        let (consume_tokens, produce) = parse_ordering(ssa, p)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, value, ty);
        let attrs = p.opt_dict()?;
        Ok(GlobalStoreGraphOp { global, value, consume_tokens, produce_token: produce.unwrap_or_else(|| token_type(ssa.cfg().interners())), attrs })
    }
}

impl IRPrint for GlobalStoreGraphOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ordering = print_ordering(ssa.cfg().interners(), p, &self.consume_tokens, Some(self.produce_token));
        format!(" {} = {}{ordering} : {}{}", Printer::attr_text(ssa.cfg().interners(), self.global), p.value(self.value), Printer::type_text(ssa.cfg().interners(), ssa.value(self.value).ty()), p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]))
    }
}
