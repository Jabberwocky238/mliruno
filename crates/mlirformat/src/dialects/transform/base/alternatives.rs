use super::*;

#[mlir::op(
    "transform.alternatives",
    traits(TransformOpInterface, IsIsolatedFromAbove, PossibleTopLevelTransformOpTrait, SingleBlock)
)]
pub struct AlternativesOp {
    pub scope: Option<ValueId>,
    pub alternatives: Vec<RegionId>,
    pub results: Vec<Ty>,
}

/// `transform.alternatives [%scope : t] [-> t, ..] [attributes {..}] { .. }, { .. }`
impl<'a> IRParse<'a> for AlternativesOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let scope = syntax::opt_typed(p, ssa)?;
        let results = if p.eat("->") { p.types()? } else { Vec::new() };
        let attrs = p.opt_attributes()?;
        let mut alternatives = Vec::new();
        while alternatives.is_empty() || p.eat(",") {
            let r = p.region(ctx, ssa)?;
            p.close_region(ssa, r, "transform.yield");
            alternatives.push(r);
        }
        Ok(Self { scope, alternatives, results, attrs })
    }
}

impl IRPrint for AlternativesOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let regions: Vec<String> = self.alternatives.iter().map(|&r| p.region_eliding(ctx, ssa, r, true, "transform.yield")).collect();
        format!("{}{}{} {}", syntax::show_typed(p, ssa, self.scope.as_slice()), syntax::arrow(ctx, &self.results), p.attributes(ctx, &self.attrs, &[]), regions.join(", "))
    }
}
