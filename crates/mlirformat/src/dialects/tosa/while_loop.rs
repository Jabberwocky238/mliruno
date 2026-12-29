use super::*;

/// `tosa.while_loop [(%a = %init, ..)] : (t, ..) -> (u, ..) { .. } do { ^bb0(..): .. } [attributes {..}]`
///
/// 同 `scf.while`：cond region 的入口参数写在初始化列表里，body region 的入口参数照常写在块标签上。
#[mlir::op(
    "tosa.while_loop",
    traits(HasRecursiveMemoryEffects, SingleBlock, AnyTypeOf<Tosa_Tensor>(input_list, output_list))
)]
pub struct WhileOp {
    pub input_list: Vec<ValueId>,
    pub cond_graph: RegionId,
    pub body_graph: RegionId,
    pub output_list: Vec<Ty>,
}

impl<'a> IRParse<'a> for WhileOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = WhileOp::default();
        p.ws();
        let assigns = if p.peek() == Some(b'(') { crate::dialects::scf::assignments(p, ssa)? } else { Vec::new() };
        p.expect(":")?;
        let fty = p.fn_ty()?;
        if fty.0.len() != assigns.len() {
            return p.err(format!("expected as many input types as operands (expected {} got {})", assigns.len(), fty.0.len()));
        }
        let mut args = Vec::new();
        for ((name, v), t) in assigns.into_iter().zip(fty.0.iter()) {
            p.typed(ssa, v, *t);
            op.input_list.push(v);
            args.push((name, *t, None));
        }
        op.output_list = fty.1;
        op.cond_graph = p.region_with_entry(ctx, ssa, args)?;
        p.expect_lit("do")?;
        op.body_graph = p.region(ctx, ssa)?;
        op.attrs = p.opt_attributes()?;
        Ok(op)
    }
}

impl IRPrint for WhileOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.region(self.cond_graph).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let mut out = crate::dialects::scf::print_assignments(p, " ", &entry, &self.input_list);
        out.push_str(&format!(" : ({}) -> ", crate::Printer::types_text(ssa.cfg().interners(), self.input_list.iter().map(|v| ssa.value(*v).ty()))));
        out.push_str(&format!("{}", crate::Printer::results_text(ssa.cfg().interners(), &self.output_list)));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.cond_graph, false));
        out.push_str(" do ");
        out.push_str(&p.region(ctx, ssa, self.body_graph, true));
        out.push_str(&p.attributes(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}
