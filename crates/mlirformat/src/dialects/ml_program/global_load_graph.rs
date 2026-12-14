use super::*;

/// `ml_program.global_load_graph @g ordering(%t -> !ml_program.token) : type`：按令牌排序的读
#[mlir::op(
    "ml_program.global_load_graph",
    traits(ReadsAny)
)]
pub struct GlobalLoadGraphOp {
    pub global: Attribute<'static>,
    #[name = "consumeTokens"]
    pub consume_tokens: Vec<ValueId>,
    pub result: Type<'static>,
    #[name = "produceToken"]
    pub produce_token: Type<'static>,
}

impl<'a> IRParse<'a> for GlobalLoadGraphOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let global = p.attr()?.into_static();
        let (consume_tokens, produce) = parse_ordering(ssa, p)?;
        p.expect(":")?;
        let result = p.ty()?.into_static();
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(GlobalLoadGraphOp { global, consume_tokens, result, produce_token: produce.unwrap_or_else(token_type), attrs })
    }
}

impl IRPrint for GlobalLoadGraphOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ordering = print_ordering(p, &self.consume_tokens, &Some(self.produce_token.clone()));
        format!(" {}{ordering} : {}{}", self.global, self.result, p.attr_dict(&self.attrs, &[]))
    }
}
