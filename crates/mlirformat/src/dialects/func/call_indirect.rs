use super::*;

/// `func.call_indirect %callee(%args) {attrs} : (ins) -> outs`
#[mlir::op(
    "func.call_indirect",
    traits(AnyType(callee_operands, results), CalleeTypes(callee, callee_operands, results))
)]
pub struct CallIndirect {
    pub callee: ValueId,
    #[name = "calleeOperands"]
    pub callee_operands: Vec<ValueId>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for CallIndirect {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let callee = p.value(ssa)?;
        p.expect("(")?;
        let callee_operands = p.values(ssa)?;
        p.expect(")")?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let f = p.fn_ty()?;
        p.typed(ssa, callee, Type::Function(Box::new(f.clone())));
        for (v, t) in callee_operands.iter().zip(&f.inputs) {
            p.typed(ssa, *v, t.clone());
        }
        let results = f.results.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        Ok(CallIndirect { callee, callee_operands, results, attrs })
    }
}

impl IRPrint for CallIndirect {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let ins: Vec<Type<'_>> = self.callee_operands.iter().map(|v| ssa.value(*v).ty().clone()).collect();
        format!(" {}({}){} : {}", p.value(self.callee), p.values(&self.callee_operands), p.attr_dict(&self.attrs, &[]), Signature(&ins, &self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>()))
    }
}
