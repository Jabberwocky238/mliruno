use super::*;

/// `scf.index_switch %arg {attrs} [-> t, ..]` 换行 `case 1 { .. }` .. 换行 `default { .. }`
#[mlir::op(
    "scf.index_switch",
    traits(HasRecursiveMemoryEffects, SingleBlock),
    verify(SwitchCases(cases, default_region, case_regions, results))
)]
pub struct IndexSwitch {
    #[dtype(is = index)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attribute<'static>,
    #[name = "defaultRegion"]
    pub default_region: RegionId,
    #[name = "caseRegions"]
    pub case_regions: Vec<RegionId>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for IndexSwitch {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = IndexSwitch::default();
        op.arg = p.value(ssa)?;
        p.typed(ssa, op.arg, Type::Index);
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        if p.eat("->") {
            op.results = p.types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        // region 的顺序：default 在前、各 case 在后，但文本里 case 先出现：先读 case，最后把 default 挪到最前
        let mut values = Vec::new();
        while p.eat_kw("case") {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            values.push(if neg { (n as i64).wrapping_neg() } else { n as i64 });
            let r = p.region(ctx, ssa)?;
            p.close_region(ssa, r, "scf.yield");
            op.case_regions.push(r);
        }
        op.cases = Attribute::DenseArray { ty: Type::int(64), values: values.into() };
        p.expect_lit("default")?;
        op.default_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.default_region, "scf.yield");
        p.move_last_region_first();
        Ok(op)
    }
}

impl IRPrint for IndexSwitch {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", p.value(self.arg));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out.push(' ');
        let values = self.cases.ints().unwrap_or_default();
        for (v, r) in values.iter().zip(&self.case_regions) {
            out.push_str(&p.newline(0));
            out.push_str(&format!("case {v} "));
            out.push_str(&p.region(ctx, ssa, *r, false));
        }
        out.push_str(&p.newline(0));
        out.push_str("default ");
        out.push_str(&p.region_eliding(ctx, ssa, self.default_region, false, "scf.yield"));
        out
    }
}
