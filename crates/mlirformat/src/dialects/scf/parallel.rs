use super::*;

/// `scf.parallel (%i, ..) = (%lb, ..) to (%ub, ..) step (%s, ..) [init (%v, ..)] [-> t / (t, ..)] { .. } {attrs}`
#[mlir::op(
    "scf.parallel",
    results(results),
    traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasParallelRegion, HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct ParallelOp {
    #[slot(index_ty, name = "lowerBound")]
    pub lower_bound: Vec<ValueId>,
    #[slot(index_ty, name = "upperBound")]
    pub upper_bound: Vec<ValueId>,
    #[slot(index_ty)]
    pub step: Vec<ValueId>,
    #[slot(results, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    #[region]
    pub region: RegionId,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}

/// `(%a, %b)`
fn operands<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<Vec<ValueId>, ParseError> {
    p.expect("(")?;
    p.list(")", |p| p.value(ssa))
}

impl<'a> IRParse<'a> for ParallelOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ParallelOp { index_ty: Type::Index, ..Default::default() };
        p.expect("(")?;
        let ivs = p.list(")", |p| p.value_name())?;
        p.expect("=")?;
        op.lower_bound = operands(p, ssa)?;
        p.expect_lit("to")?;
        op.upper_bound = operands(p, ssa)?;
        p.expect_lit("step")?;
        op.step = operands(p, ssa)?;
        for v in op.lower_bound.iter().chain(&op.upper_bound).chain(&op.step) {
            p.typed(ssa, *v, Type::Index);
        }
        if p.eat_kw("init") {
            op.init_vals = operands(p, ssa)?;
        }
        if p.eat("->") {
            op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        for (v, t) in op.init_vals.iter().zip(&op.results) {
            p.typed(ssa, *v, t.clone());
        }
        let args = ivs.into_iter().map(|n| (n, Type::Index, None)).collect();
        op.region = p.region_with_entry(ctx, ssa, args)?;
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.close_region(ssa, op.region, "scf.reduce");
        Ok(op)
    }
}

impl IRPrint for ParallelOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ivs = ssa.blocks(self.region).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let mut out = format!(" ({}) = ({}) to ({}) step ({})", p.values(&ivs), p.values(&self.lower_bound), p.values(&self.upper_bound), p.values(&self.step));
        if !self.init_vals.is_empty() {
            out.push_str(&format!(" init ({})", p.values(&self.init_vals)));
        }
        out.push_str(&crate::function::print_results(&self.results, &None));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.region, false));
        out.push_str(&p.attr_dict(&self.attrs, &["operandSegmentSizes"]));
        out
    }
}
