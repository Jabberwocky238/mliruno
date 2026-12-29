use super::*;

/// `scf.execute_region [-> t / (t, ..)] [no_inline] { .. } {attrs}`
#[mlir::op(
    "scf.execute_region",
    traits(HasRecursiveMemoryEffects),
    verify(ExecuteRegionBody(region))
)]
pub struct ExecuteRegion {
    #[name = "no_inline"]
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for ExecuteRegion {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ExecuteRegion::default();
        if p.eat("->") {
            op.result = p.arrow_types()?;
        }
        op.no_inline = p.eat_kw("no_inline");
        op.region = p.region(ctx, ssa)?;
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for ExecuteRegion {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = crate::ir::Args::print_results(ssa.cfg().interners(), &self.result, &None);
        out.push(' ');
        if self.no_inline {
            out.push_str("no_inline ");
        }
        out.push_str(&p.region(ctx, ssa, self.region, false));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &["no_inline"]));
        out
    }
}
