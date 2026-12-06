use super::*;

/// `scf.while [(%a = %init, ..)] : (t, ..) -> (u, ..) { .. } do { ^bb0(..): .. } [attributes {..}]`
///
/// before region 的入口参数写在前面的初始化列表里；after region 的入口参数照常写在块标签上。
#[mlir::op(
    "scf.while",
    results(results),
    traits(HasRecursiveMemoryEffects, SingleBlock)
)]
pub struct While {
    #[slot(inits_ty)]
    pub inits: Vec<ValueId>,
    #[region]
    pub before: RegionId,
    #[region]
    pub after: RegionId,
    pub inits_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for While {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = While::default();
        p.ws();
        let assigns = if p.peek() == Some(b'(') { super::assignments(p, ssa)? } else { Vec::new() };
        p.expect(":")?;
        let fty = p.fn_ty()?;
        if fty.inputs.len() != assigns.len() {
            return p.err(format!("expected as many input types as operands (expected {} got {})", assigns.len(), fty.inputs.len()));
        }
        let mut args = Vec::new();
        for ((name, v), t) in assigns.into_iter().zip(fty.inputs.iter()) {
            p.typed(ssa, v, t.clone());
            op.inits.push(v);
            op.inits_ty.push(t.clone().into_static());
            args.push((name, t.clone(), None));
        }
        op.results = fty.results.iter().cloned().map(IntoStatic::into_static).collect();
        op.before = p.region_with_entry(ctx, ssa, args)?;
        p.expect_lit("do")?;
        op.after = p.region(ctx, ssa)?;
        op.attrs = p.opt_attributes()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for While {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.blocks(self.before).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let mut out = super::print_assignments(p, " ", &entry, &self.inits);
        let ins: Vec<Type<'_>> = self.inits.iter().map(|v| ssa.value_type(*v).clone()).collect();
        out.push_str(&format!(" : ({}) -> ", crate::join_types(&ins)));
        match &self.results[..] {
            [t] if !matches!(t, Type::Function(_)) => out.push_str(&format!("{t}")),
            ts => out.push_str(&format!("({})", crate::join_types(ts))),
        }
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.before, false));
        out.push_str(" do ");
        out.push_str(&p.region(ctx, ssa, self.after, true));
        out.push_str(&p.attributes(&self.attrs, &[]));
        out
    }
}
