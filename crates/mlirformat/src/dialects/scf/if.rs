use super::*;

/// `scf.if %cond [-> (t, ..)] { .. } [else { .. }] {attrs}`：没有结果时省略隐式的 `scf.yield`
#[mlir::op(
    "scf.if",
    traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, NoRegionArguments, RecursivelySpeculatableImplTrait, SingleBlock, I1(condition), IfBranches(then_region, else_region, results))
)]
pub struct If {
    #[dtype(is = i1)]
    pub condition: ValueId,
    #[name = "thenRegion"]
    pub then_region: RegionId,
    #[name = "elseRegion"]
    pub else_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for If {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = If::default();
        op.condition = p.value(ssa)?;
        p.typed(ssa, op.condition, Type::int(1));
        if p.eat("->") {
            op.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        op.then_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.then_region, "scf.yield");
        if p.eat_kw("else") {
            op.else_region = p.region(ctx, ssa)?;
            p.close_region(ssa, op.else_region, "scf.yield");
        } else {
            op.else_region = p.empty_region(ssa);
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for If {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", p.value(self.condition));
        let region = |r| if self.results.is_empty() { p.region_eliding(ctx, ssa, r, false, "scf.yield") } else { p.region(ctx, ssa, r, false) };
        if !self.results.is_empty() {
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out.push(' ');
        out.push_str(&region(self.then_region));
        if !ssa.region(self.else_region).blocks().is_empty() {
            out.push_str(" else ");
            out.push_str(&region(self.else_region));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
