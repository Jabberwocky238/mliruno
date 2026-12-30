use super::*;

#[mlir::op(
    "transform.foreach",
    traits(TransformOpInterface, SingleBlock)
)]
pub struct ForeachOp {
    pub targets: Vec<ValueId>,
    pub with_zip_shortest: bool,
    pub body: RegionId,
    pub results: Vec<Ty>,
}

/// `transform.foreach %t, .. [with_zip_shortest] : t, .. [-> t, ..] { .. } {attrs}`
impl<'a> IRParse<'a> for ForeachOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let targets = p.values(ssa)?;
        let with_zip_shortest = p.eat_kw("with_zip_shortest");
        p.expect(":")?;
        syntax::read_types(p, ssa, &targets)?;
        let results = if p.eat("->") { p.types()? } else { Vec::new() };
        let body = p.region(ctx, ssa)?;
        p.close_region(ssa, body, "transform.yield");
        let mut op = Self { targets, with_zip_shortest, body, results, ..Self::default() };
        let attrs = p.opt_dict()?;
        op.__absorb_attrs(ctx, attrs).or_else(|m| p.err(m))?;
        Ok(op)
    }
}

impl IRPrint for ForeachOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        format!(
            " {}{} : {}{} {}{}",
            p.values(&self.targets),
            if self.with_zip_shortest { " with_zip_shortest" } else { "" },
            Printer::tys(ctx, syntax::types_of(ssa, &self.targets)),
            syntax::arrow(ctx, &self.results),
            p.region_eliding(ctx, ssa, self.body, true, "transform.yield"),
            p.attr_dict(ctx, &self.attrs, &[])
        )
    }
}
