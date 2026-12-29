use super::*;

/// `scf.while [(%a = %init, ..)] : (t, ..) -> (u, ..) { .. } do { ^bb0(..): .. } [attributes {..}]`
///
/// before region 的入口参数写在前面的初始化列表里；after region 的入口参数照常写在块标签上。
#[mlir::op(
    "scf.while",
    traits(HasRecursiveMemoryEffects, SingleBlock),
    verify(WhileRegions(before, after), WhileLoop(inits, before, after, results))
)]
pub struct While {
    pub inits: Vec<ValueId>,
    pub before: RegionId,
    pub after: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for While {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = While::default();
        p.ws();
        let assigns = if p.peek() == Some(b'(') { super::assignments(p, ssa)? } else { Vec::new() };
        p.expect(":")?;
        let fty = p.fn_ty()?;
        if fty.0.len() != assigns.len() {
            return p.err(format!("expected as many input types as operands (expected {} got {})", assigns.len(), fty.0.len()));
        }
        let mut args = Vec::new();
        for ((name, v), t) in assigns.into_iter().zip(fty.0.iter()) {
            p.typed(ssa, v, *t);
            op.inits.push(v);
            args.push((name, *t, None));
        }
        op.results = fty.1;
        op.before = p.region_with_entry(ctx, ssa, args)?;
        p.expect_lit("do")?;
        op.after = p.region(ctx, ssa)?;
        op.attrs = p.opt_attributes()?;
        Ok(op)
    }
}

impl IRPrint for While {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.region(self.before).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let mut out = super::print_assignments(p, " ", &entry, &self.inits);
        out.push_str(&format!(" : ({}) -> ", crate::Printer::types_text(ssa.cfg().interners(), self.inits.iter().map(|v| ssa.value(*v).ty()))));
        out.push_str(&format!("{}", crate::Printer::results_text(ssa.cfg().interners(), &self.results)));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.before, false));
        out.push_str(" do ");
        out.push_str(&p.region(ctx, ssa, self.after, true));
        out.push_str(&p.attributes(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}
