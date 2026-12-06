use super::*;

/// `affine.if #set(%d, ..)[%s, ..] [-> t] { .. } [else { .. }] {attrs}`：没有结果时省略隐式的 `affine.yield`
#[mlir::op(
    "affine.if",
    results(results),
    traits(HasRecursiveMemoryEffects, NoRegionArguments, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator)
)]
pub struct IfOp {
    #[slot(index_ty)]
    pub operands: Vec<ValueId>,
    pub condition: Attribute<'static>,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for IfOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = IfOp { index_ty: Type::Index, ..Default::default() };
        op.condition = p.attr()?.into_static();
        let Ok(set) = AffineSet::try_from(&op.condition) else { return p.err("affine.if: expected an integer set") };
        let dims;
        (op.operands, dims) = read_call(p, ssa)?;
        if set.dims as usize != dims || (set.dims + set.syms) as usize != op.operands.len() {
            return p.err("affine.if: operand count and integer set dim / symbol count must match");
        }
        if p.eat("->") {
            op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        op.then_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.then_region, "affine.yield");
        if p.eat_kw("else") {
            op.else_region = p.region(ctx, ssa)?;
            p.close_region(ssa, op.else_region, "affine.yield");
        } else {
            op.else_region = p.empty_region(ssa);
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for IfOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let dims = AffineSet::try_from(&self.condition).map_or(0, |s| s.dims as usize);
        let mut out = format!(" {}{}{} ", self.condition, show_call(p, &self.operands, dims), show_arrow(&self.results));
        let region = |r| if self.results.is_empty() { p.region_eliding(ctx, ssa, r, false, "affine.yield") } else { p.region(ctx, ssa, r, false) };
        out.push_str(&region(self.then_region));
        if !ssa.blocks(self.else_region).is_empty() {
            out.push_str(" else ");
            out.push_str(&region(self.else_region));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
