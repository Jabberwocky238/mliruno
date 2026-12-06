use super::*;

/// `tosa.while_loop [(%a = %init, ..)] : (t, ..) -> (u, ..) { .. } do { ^bb0(..): .. } [attributes {..}]`
///
/// 同 `scf.while`：cond region 的入口参数写在初始化列表里，body region 的入口参数照常写在块标签上。
#[mlir::op(
    "tosa.while_loop",
    results(output_list),
    traits(HasRecursiveMemoryEffects, SingleBlock, TosaResolvableShapeOperands)
)]
pub struct WhileOp {
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    #[region]
    pub cond_graph: RegionId,
    #[region]
    pub body_graph: RegionId,
    pub input_list_ty: Vec<Type<'static>>,
    pub output_list: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for WhileOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = WhileOp::default();
        p.ws();
        let assigns = if p.peek() == Some(b'(') { crate::dialects::scf::assignments(p, ssa)? } else { Vec::new() };
        p.expect(":")?;
        let fty = p.fn_ty()?;
        if fty.inputs.len() != assigns.len() {
            return p.err(format!("expected as many input types as operands (expected {} got {})", assigns.len(), fty.inputs.len()));
        }
        let mut args = Vec::new();
        for ((name, v), t) in assigns.into_iter().zip(fty.inputs.iter()) {
            p.typed(ssa, v, t.clone());
            op.input_list.push(v);
            op.input_list_ty.push(t.clone().into_static());
            args.push((name, t.clone(), None));
        }
        op.output_list = fty.results.iter().cloned().map(IntoStatic::into_static).collect();
        op.cond_graph = p.region_with_entry(ctx, ssa, args)?;
        p.expect_lit("do")?;
        op.body_graph = p.region(ctx, ssa)?;
        op.attrs = p.opt_attributes()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for WhileOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.blocks(self.cond_graph).first().map(|b| ssa.args(*b).to_vec()).unwrap_or_default();
        let mut out = crate::dialects::scf::print_assignments(p, " ", &entry, &self.input_list);
        let ins: Vec<Type<'_>> = self.input_list.iter().map(|v| ssa.value_type(*v).clone()).collect();
        out.push_str(&format!(" : ({}) -> ", mlircontext::Type::join(&ins)));
        match &self.output_list[..] {
            [t] if !matches!(t, Type::Function(_)) => out.push_str(&format!("{t}")),
            ts => out.push_str(&format!("({})", mlircontext::Type::join(ts))),
        }
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.cond_graph, false));
        out.push_str(" do ");
        out.push_str(&p.region(ctx, ssa, self.body_graph, true));
        out.push_str(&p.attributes(&self.attrs, &[]));
        out
    }
}
