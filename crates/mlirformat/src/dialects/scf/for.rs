use super::*;

/// `scf.for [unsigned] %iv = %lb to %ub step %s [iter_args(%a = %init, ..) -> (t, ..)] [: t] { .. } {attrs}`
///
/// 归纳变量与迭代参数是函数体入口块的参数，写在 region 之前；没有迭代参数时省略隐式的 `scf.yield`。
#[mlir::op(
    "scf.for",
    traits(AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, SingleBlock, AnySignlessIntegerOrIndex(lower_bound, upper_bound, step), AllTypesMatch(lower_bound, upper_bound, step), AllTypesMatch(init_args, results), ForLoop(lower_bound, init_args, region, results))
)]
pub struct For {
    #[name = "lowerBound"]
    pub lower_bound: ValueId,
    #[name = "upperBound"]
    pub upper_bound: ValueId,
    pub step: ValueId,
    #[name = "initArgs"]
    pub init_args: Vec<ValueId>,
    #[name = "unsignedCmp"]
    pub unsigned_cmp: bool,
    pub region: RegionId,
    pub results: Vec<Ty>,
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
            op.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        if iters.len() != op.results.len() {
            return p.err("mismatch in number of loop-carried values and defined values");
        }
        let ty: Type<'a> = if p.eat(":") { p.ty()? } else { Type::Index };
        let mut args = vec![(iv, ty.clone(), None)];
        for ((name, init), t) in iters.into_iter().zip(&op.results) {
            op.init_args.push(init);
            let t = ssa.interners().legacy_type(*t).clone();
            p.typed(ssa, init, t.clone());
            args.push((name, t, None));
        }
        op.region = p.region_with_entry(ctx, ssa, args)?;
        p.close_region(ssa, op.region, "scf.yield");
        for v in [op.lower_bound, op.upper_bound, op.step] {
            p.typed(ssa, v, ty.clone().into_static());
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
        let entry = ssa.region(self.region).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let iv = entry.first().map_or_else(String::new, |v| p.value(*v));
        out.push_str(&format!(" {iv} = {} to {} step {}", p.value(self.lower_bound), p.value(self.upper_bound), p.value(self.step)));
        out.push_str(&super::print_assignments(p, " iter_args", entry.get(1..).unwrap_or(&[]), &self.init_args));
        if !self.init_args.is_empty() {
            let ts: Vec<Type<'_>> = self.init_args.iter().map(|v| ssa.value(*v).ty().clone()).collect();
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&ts)));
        }
        out.push(' ');
        let ty = ssa.value(self.lower_bound).ty();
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
