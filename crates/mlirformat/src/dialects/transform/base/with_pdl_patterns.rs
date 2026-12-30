use super::*;

#[mlir::op(
    "transform.with_pdl_patterns",
    traits(TransformOpInterface, NoTerminator, PossibleTopLevelTransformOpTrait, SymbolTable),
    verify(WithPdlPatterns(body))
)]
pub struct WithPDLPatternsOp {
    pub root: Option<ValueId>,
    pub body: RegionId,
}

/// `transform.with_pdl_patterns [%root : t] [attributes {..}] { .. }`
impl<'a> IRParse<'a> for WithPDLPatternsOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let root = syntax::opt_typed(p, ssa)?;
        let attrs = p.opt_attributes()?;
        Ok(Self { root, body: p.region(ctx, ssa)?, attrs })
    }
}

impl IRPrint for WithPDLPatternsOp {
    const DEFAULT_DIALECT: &str = "transform";

    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        format!("{}{} {}", syntax::show_typed(p, ssa, self.root.as_slice()), p.attributes(ctx, &self.attrs, &[]), p.region(ctx, ssa, self.body, true))
    }
}
