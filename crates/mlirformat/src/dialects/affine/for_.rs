use super::*;

/// `affine.for %i = lb to ub [step c] [iter_args(%a = %init, ..) -> (t, ..)] { .. } {attrs}`
///
/// 界见 [`read_bound`]（下界多结果时写 `max`、上界写 `min`）；没有迭代参数时省略隐式的 `affine.yield`。
#[mlir::op(
    "affine.for",
    traits(AttrSizedOperandSegments, AutomaticAllocationScope, ConditionallySpeculatable, HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator, AllTypesMatch(inits, results), AllTypesMatch(lower_bound_operands, upper_bound_operands))
)]
pub struct ForOp {
    #[name = "lowerBoundOperands"]
    #[dtype(is = index)]
    pub lower_bound_operands: Vec<ValueId>,
    #[name = "upperBoundOperands"]
    pub upper_bound_operands: Vec<ValueId>,
    pub inits: Vec<ValueId>,
    #[name = "lowerBoundMap"]
    pub lower_bound_map: Attribute<'static>,
    #[name = "upperBoundMap"]
    pub upper_bound_map: Attribute<'static>,
    #[attr(int = "index")]
    pub step: Attribute<'static>,
    pub region: RegionId,
    pub results: Vec<Ty>,
}

impl ForOp {
    /// 步长（整数）
    pub fn step_value(&self) -> i64 {
        match &self.step {
            a @ Attribute::Int { .. } => a.as_i64().unwrap_or(1),
            _ => 1,
        }
    }
}

impl<'a> IRParse<'a> for ForOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ForOp ::default();
        let iv = p.value_name()?;
        p.expect("=")?;
        (op.lower_bound_map, op.lower_bound_operands) = read_bound(p, ssa, "max")?;
        p.expect_lit("to")?;
        (op.upper_bound_map, op.upper_bound_operands) = read_bound(p, ssa, "min")?;
        let step: i64 = if p.eat_kw("step") {
            p.ws();
            p.number()?
        } else {
            1
        };
        if step <= 0 {
            return p.err("expected step to be representable as a positive signed integer");
        }
        op.step = Attribute::of_int(step as i128, Type::Index);
        let mut iters = Vec::new();
        if p.eat_kw("iter_args") {
            iters = crate::dialects::scf::assignments(p, ssa)?;
            p.expect("->")?;
            op.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        if iters.len() != op.results.len() {
            return p.err("mismatch between the number of loop-carried values and results");
        }
        let mut args = vec![(iv, Type::Index, None)];
        for ((name, init), t) in iters.into_iter().zip(&op.results) {
            op.inits.push(init);
            let t = ssa.interners().legacy_type(*t).clone();
            p.typed(ssa, init, t.clone());
            args.push((name, t, None));
        }
        op.region = p.region_with_entry(ctx, ssa, args)?;
        p.close_region(ssa, op.region, "affine.yield");
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for ForOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.region(self.region).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let iv = entry.first().map_or_else(String::new, |v| p.value(*v));
        let lb = show_bound(p, &self.lower_bound_map, &self.lower_bound_operands, "max");
        let ub = show_bound(p, &self.upper_bound_map, &self.upper_bound_operands, "min");
        let mut out = format!(" {iv} = {lb} to {ub}");
        if self.step_value() != 1 {
            out.push_str(&format!(" step {}", self.step_value()));
        }
        out.push_str(&crate::dialects::scf::print_assignments(p, " iter_args", entry.get(1..).unwrap_or(&[]), &self.inits));
        if !self.inits.is_empty() {
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out.push(' ');
        if self.inits.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.region, false, "affine.yield"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.region, false));
        }
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
