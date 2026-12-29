use super::*;

/// `tosa.cond_if %c [(%a = %x, ..)] : tensor<i1> [(t, ..)] -> r { .. } [else { .. }] {attrs}`
///
/// 初始化列表里的名字只是 then region 入口块参数的回显：读时不定义它们（入口块照常写 `^bb0(..)`），
/// 写时取 then region 入口块参数的名字。没有输入时 `-> ..` 照常写（MLIR 的 `printArrowTypeList`）。
#[mlir::op(
    "tosa.cond_if",
    traits(HasRecursiveMemoryEffects, SingleBlock, AnyTypeOf<Tosa_I1Tensor>(condition), AnyTypeOf<Tosa_Tensor>(input_list, output_list))
)]
pub struct IfOp {
    pub condition: ValueId,
    pub input_list: Vec<ValueId>,
    pub then_graph: RegionId,
    pub else_graph: RegionId,
    pub output_list: Vec<Ty>,
}

impl<'a> IRParse<'a> for IfOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = IfOp { condition: p.value(ssa)?, ..Default::default() };
        p.ws();
        let list = p.peek() == Some(b'(');
        let assigns = if list { crate::dialects::scf::assignments(p, ssa)? } else { Vec::new() };
        if !p.eat(":") {
            return p.err("expected type for condition operand");
        }
        let cond = p.ty()?;
        p.typed(ssa, op.condition, cond);
        if list {
            let fty = p.fn_ty()?;
            if fty.0.len() != assigns.len() {
                return p.err(format!("expected as many input types as operands (expected {} got {})", assigns.len(), fty.0.len()));
            }
            for ((_, v), t) in assigns.into_iter().zip(&fty.0) {
                p.typed(ssa, v, *t);
                op.input_list.push(v);
            }
            op.output_list = fty.1;
        } else if p.eat("->") {
            op.output_list = p.arrow_types()?;
        }
        op.then_graph = p.region(ctx, ssa)?;
        op.else_graph = if p.eat_kw("else") { p.region(ctx, ssa)? } else { p.empty_region(ssa) };
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for IfOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let entry = ssa.region(self.then_graph).blocks().first().map(|b| ssa.block(*b).args().to_vec()).unwrap_or_default();
        let mut out = format!(" {}", p.value(self.condition));
        out.push_str(&crate::dialects::scf::print_assignments(p, " ", &entry, &self.input_list));
        out.push_str(&format!(" : {}", Printer::type_text(ssa.cfg().interners(), ssa.value(self.condition).ty())));
        if !self.input_list.is_empty() {
            out.push_str(&format!(" ({})", crate::Printer::types_text(ssa.cfg().interners(), self.input_list.iter().map(|v| ssa.value(*v).ty()))));
        }
        out.push_str(&format!(" -> {}", crate::Printer::results_text(ssa.cfg().interners(), &self.output_list)));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.then_graph, true));
        if !ssa.region(self.else_graph).blocks().is_empty() {
            out.push_str(" else ");
            out.push_str(&p.region(ctx, ssa, self.else_graph, true));
        }
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}
