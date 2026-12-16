use super::*;

/// `ml_program.global_store_graph @g = %v ordering(%t -> !ml_program.token) : type`：按令牌排序的写
#[mlir::op(
    "ml_program.global_store_graph",
    traits(ReadsAny, SymbolRefAttr(global), AnyType(value), AnyTypeOf<MLProgram_TokenType>(consume_tokens), AnyTypeOf<MLProgram_TokenType>(produce_token))
)]
pub struct GlobalStoreGraphOp {
    pub global: Attribute<'static>,
    pub value: ValueId,
    #[name = "consumeTokens"]
    pub consume_tokens: Vec<ValueId>,
    #[name = "produceToken"]
    pub produce_token: Ty,
}

impl<'a> IRParse<'a> for GlobalStoreGraphOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let global = p.attr()?.into_static();
        p.expect("=")?;
        let value = p.value(ssa)?;
        let (consume_tokens, produce) = parse_ordering(ssa, p)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, value, ty);
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(GlobalStoreGraphOp { global, value, consume_tokens, produce_token: ssa.interners().legacy_ty(&produce.unwrap_or_else(token_type)), attrs })
    }
}

impl IRPrint for GlobalStoreGraphOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ordering = print_ordering(p, &self.consume_tokens, &Some(ssa.interners().legacy_type(self.produce_token).clone()));
        format!(" {} = {}{ordering} : {}{}", self.global, p.value(self.value), ssa.value(self.value).ty(), p.attr_dict(&self.attrs, &[]))
    }
}
