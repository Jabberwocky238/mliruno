use super::*;

/// `scf.for [unsigned] %iv = %lb to %ub step %s [iter_args(%a = %init, ..) -> (t, ..)] [: t] { .. } {attrs}`
///
/// 归纳变量与迭代参数是函数体入口块的参数，写在 region 之前；没有迭代参数时省略隐式的 `scf.yield`。
#[mlir::op(
    "scf.for",
    results(results),
    traits(AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct For {
    #[slot(bound_ty, name = "lowerBound")]
    pub lower_bound: ValueId,
    #[slot(bound_ty, name = "upperBound")]
    pub upper_bound: ValueId,
    #[slot(bound_ty)]
    pub step: ValueId,
    #[slot(results, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "unsignedCmp")]
    pub unsigned_cmp: bool,
    #[region]
    pub region: RegionId,
    pub bound_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for For {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = For { unsigned_cmp: p.eat_kw("unsigned"), ..Default::default() };
        let iv = p.value_name()?;
        p.expect("=")?;
        op.lower_bound = p.value(ssa)?;
        p.expect_lit("to")?;
        op.upper_bound = p.value(ssa)?;
        p.expect_lit("step")?;
        op.step = p.value(ssa)?;
        let mut iters = Vec::new();
        if p.eat_kw("iter_args") {
            iters = super::assignments(p, ssa)?;
            p.expect("->")?;
            op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        if iters.len() != op.results.len() {
            return p.err("mismatch in number of loop-carried values and defined values");
        }
        let ty: Type<'a> = if p.eat(":") { p.ty()? } else { Type::Index };
        let mut args = vec![(iv, ty.clone(), None)];
        for ((name, init), t) in iters.into_iter().zip(&op.results) {
            op.init_args.push(init);
            p.typed(ssa, init, t.clone());
            args.push((name, t.clone(), None));
        }
        op.region = p.region_with_entry(ctx, ssa, args)?;
        p.close_region(ssa, op.region, "scf.yield");
        op.bound_ty = ty.into_static();
        for v in [op.lower_bound, op.upper_bound, op.step] {
            p.typed(ssa, v, op.bound_ty.clone());
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for For {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        if self.unsigned_cmp {
            out.push_str(" unsigned");
        }
        let entry = ssa.blocks(self.region).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let iv = entry.first().map_or_else(String::new, |v| p.value(*v));
        out.push_str(&format!(" {iv} = {} to {} step {}", p.value(self.lower_bound), p.value(self.upper_bound), p.value(self.step)));
        out.push_str(&super::print_assignments(p, " iter_args", entry.get(1..).unwrap_or(&[]), &self.init_args));
        if !self.init_args.is_empty() {
            let ts: Vec<Type<'_>> = self.init_args.iter().map(|v| ssa.value_type(*v).clone()).collect();
            out.push_str(&format!(" -> ({})", crate::join_types(&ts)));
        }
        out.push(' ');
        let ty = ssa.value_type(self.lower_bound);
        if !matches!(ty, Type::Index) {
            out.push_str(&format!(" : {ty} "));
        }
        if self.init_args.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.region, false, "scf.yield"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.region, false));
        }
        out.push_str(&p.attr_dict(&self.attrs, &["unsignedCmp"]));
        out
    }
}
