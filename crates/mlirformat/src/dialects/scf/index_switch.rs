use super::*;

use mlircontext::Attr;

use crate::Const;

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
    pub cases: Attr,
    #[name = "defaultRegion"]
    pub default_region: RegionId,
    #[name = "caseRegions"]
    pub case_regions: Vec<RegionId>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for IndexSwitch {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = IndexSwitch::default();
        op.arg = p.value(ssa)?;
        p.typed(ssa, op.arg, Ty::INDEX);
        op.attrs = p.opt_dict()?;
        if p.eat("->") {
            op.results = p.types()?;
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
        op.cases = ssa.cfg().interners().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() });
        p.expect_lit("default")?;
        op.default_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.default_region, "scf.yield");
        p.move_last_region_first();
        Ok(op)
    }
}

impl IRPrint for IndexSwitch {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", p.value(self.arg));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", crate::Printer::types_text(ssa.cfg().interners(), self.results.iter().copied())));
        }
        out.push(' ');
        let values = Const::ints_of(ssa.cfg().interners(), self.cases).unwrap_or_default();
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
