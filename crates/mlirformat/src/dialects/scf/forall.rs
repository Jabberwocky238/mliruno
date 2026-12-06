use super::*;

/// `scf.forall (%i, ..) in (%ub / 4, ..)` 或 `= (lb..) to (ub..) step (s..)`，
/// 再 `[shared_outs(%o = %init, ..) -> (t, ..)] { .. } {attrs}`
///
/// 下界全为 0、步长全为 1 时（动态值是 `arith.constant` 的也算）写成 `in` 形式。
#[mlir::op(
    "scf.forall",
    results(results),
    traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasParallelRegion, HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct ForallOp {
    #[slot(index_ty, name = "dynamicLowerBound")]
    pub dynamic_lower_bound: Vec<ValueId>,
    #[slot(index_ty, name = "dynamicUpperBound")]
    pub dynamic_upper_bound: Vec<ValueId>,
    #[slot(index_ty, name = "dynamicStep")]
    pub dynamic_step: Vec<ValueId>,
    #[slot(results)]
    pub outputs: Vec<ValueId>,
    #[attr(name = "staticLowerBound", dense = "i64")]
    pub static_lower_bound: Attribute<'static>,
    #[attr(name = "staticUpperBound", dense = "i64")]
    pub static_upper_bound: Attribute<'static>,
    #[attr(name = "staticStep", dense = "i64")]
    pub static_step: Attribute<'static>,
    #[attr(name = "mapping")]
    pub mapping: Option<Attribute<'static>>,
    #[region]
    pub region: RegionId,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    pub results: Vec<Type<'static>>,
}

fn filled(n: usize, v: i64) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(64), values: (0..n).map(|_| mlircontext::Str::from(format!("{v}"))).collect() }
}

/// 混合列表（静态值，`i64::MIN` 处依次取动态值）是否全为 `want`：动态值要是 `arith.constant want`
fn all_const(ssa: &SsaCfg<'_>, statics: &Attribute<'_>, dynamic: &[ValueId], want: i64) -> bool {
    let mut d = dynamic.iter();
    statics.dense_values().unwrap_or_default().into_iter().all(|v| {
        if v != i64::MIN {
            return v == want;
        }
        let Some(x) = d.next() else { return false };
        let Some(o) = ssa.defining_op(*x) else { return false };
        let op = ssa.op(o);
        let value = match op.props() {
            Some(Attribute::Dict(ps)) => ps.iter().find(|a| &*a.name == "value").and_then(|a| a.value.clone()),
            _ => None,
        };
        op.name() == "arith.constant" && matches!(value, Some(Attribute::Int { lit, .. }) if lit.parse::<i64>() == Ok(want))
    })
}

impl<'a> IRParse<'a> for ForallOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = ForallOp { index_ty: Type::Index, ..Default::default() };
        p.expect("(")?;
        let ivs = p.list(")", |p| p.value_name())?;
        if p.eat_kw("in") {
            (op.dynamic_upper_bound, op.static_upper_bound) = crate::parse_index_list_in(p, ssa, "(", ")")?;
            op.static_lower_bound = filled(ivs.len(), 0);
            op.static_step = filled(ivs.len(), 1);
        } else {
            p.expect("=")?;
            (op.dynamic_lower_bound, op.static_lower_bound) = crate::parse_index_list_in(p, ssa, "(", ")")?;
            p.expect_lit("to")?;
            (op.dynamic_upper_bound, op.static_upper_bound) = crate::parse_index_list_in(p, ssa, "(", ")")?;
            p.expect_lit("step")?;
            (op.dynamic_step, op.static_step) = crate::parse_index_list_in(p, ssa, "(", ")")?;
        }
        for v in op.dynamic_lower_bound.iter().chain(&op.dynamic_upper_bound).chain(&op.dynamic_step) {
            p.typed(ssa, *v, Type::Index);
        }
        let mut outs = Vec::new();
        if p.eat_kw("shared_outs") {
            outs = super::assignments(p, ssa)?;
            if p.eat("->") {
                op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
            }
        }
        let mut args: Vec<_> = ivs.into_iter().map(|n| (n, Type::Index, None)).collect();
        for ((name, v), t) in outs.into_iter().zip(&op.results) {
            p.typed(ssa, v, t.clone());
            op.outputs.push(v);
            args.push((name, t.clone(), None));
        }
        op.region = p.region_with_entry(ctx, ssa, args)?;
        p.close_region(ssa, op.region, "scf.forall.in_parallel");
        let mut attrs: Vec<mlircontext::NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        if let Some(i) = attrs.iter().position(|a| &*a.name == "mapping") {
            op.mapping = attrs.remove(i).value;
        }
        op.attrs = attrs;
        Ok(op)
    }
}

impl IRPrint for ForallOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.blocks(self.region).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let n = self.static_upper_bound.dense_values().map_or(0, |v| v.len());
        let (ivs, outs) = entry.split_at(n.min(entry.len()));
        let mut out = format!(" ({}", p.values(ivs));
        let list = |d: &[ValueId], s: &Attribute<'static>| crate::print_index_list_in(p, d, s, "(", ")");
        if all_const(ssa, &self.static_lower_bound, &self.dynamic_lower_bound, 0) && all_const(ssa, &self.static_step, &self.dynamic_step, 1) {
            out.push_str(&format!(") in {}", list(&self.dynamic_upper_bound, &self.static_upper_bound)));
        } else {
            out.push_str(&format!(
                ") = {} to {} step {}",
                list(&self.dynamic_lower_bound, &self.static_lower_bound),
                list(&self.dynamic_upper_bound, &self.static_upper_bound),
                list(&self.dynamic_step, &self.static_step)
            ));
        }
        out.push_str(&super::print_assignments(p, " shared_outs", outs, &self.outputs));
        out.push(' ');
        if !outs.is_empty() {
            out.push_str(&format!("-> ({}) ", crate::join_types(&self.results)));
        }
        if self.results.is_empty() {
            out.push_str(&p.region_eliding(ctx, ssa, self.region, false, "scf.forall.in_parallel"));
        } else {
            out.push_str(&p.region(ctx, ssa, self.region, false));
        }
        let mut attrs = self.attrs.clone();
        if let Some(m) = &self.mapping {
            attrs.push(crate::named("mapping", m.clone()));
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
        }
        out.push_str(&p.attr_dict(&attrs, &["operandSegmentSizes"]));
        out
    }
}
